use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Paragraph, Row, Table, TableState};

use crate::app::{AppState, PaneFocus, SidebarEntry, SyncStatus};
use crate::domain::{Repository, compute_pagination, format_page_indicator};
use crate::ui::theme;

/// Renders the right-hand Repositories table for the active sidebar entry.
#[allow(clippy::too_many_lines)]
pub fn render(frame: &mut Frame, area: Rect, state: &AppState, visible: &[&Repository]) {
    let focused = state.focus == PaneFocus::Repos;
    let selected_suffix = if state.selected_repo_ids.is_empty() {
        String::new()
    } else {
        format!(" [{} selected]", state.selected_repo_ids.len())
    };
    let filter_suffix = if state.filter_editing {
        format!(" [/{}_]", state.filter_query)
    } else if !state.filter_query.is_empty() {
        format!(" [/{}]", state.filter_query)
    } else {
        String::new()
    };
    let order_label = state.active_list_order_state().label();
    let active_title = match state.active_sidebar_entry() {
        SidebarEntry::AllStars => {
            format!(
                " All Stars ({}) · {order_label}{filter_suffix}{selected_suffix} ",
                visible.len()
            )
        }
        SidebarEntry::Uncategorized => {
            format!(
                " Uncategorized ({}) · {order_label}{filter_suffix}{selected_suffix} ",
                visible.len()
            )
        }
        SidebarEntry::List(idx) => {
            if let Some(list) = state.lists.get(idx) {
                let dirty_suffix = if state.is_list_dirty(&list.id) {
                    " *unsaved order"
                } else {
                    ""
                };
                format!(
                    " [{}] ({}) · {order_label}{dirty_suffix}{filter_suffix}{selected_suffix} ",
                    list.name,
                    visible.len()
                )
            } else {
                format!(
                    " [List] ({}) · {order_label}{filter_suffix}{selected_suffix} ",
                    visible.len()
                )
            }
        }
    };

    let visible_rows = usize::from(area.height.saturating_sub(3)).max(1);
    let page_info = compute_pagination(visible.len(), state.selected_repo, visible_rows);
    let available_right = usize::from(area.width)
        .saturating_sub(active_title.chars().count())
        .saturating_sub(4);

    let mut block = theme::rounded_block(&active_title, focused);
    if let Some(indicator) = format_page_indicator(&page_info, available_right) {
        block = block.title_top(Line::from(format!(" {indicator} ")).right_aligned());
    }

    if state.sync_status == SyncStatus::Loading && !state.has_synced_once && visible.is_empty() {
        let spinner = state.spinner_glyph();
        let summary = state.sync_progress.as_ref().map_or_else(
            || "Connecting to GitHub...".to_owned(),
            crate::domain::SyncProgress::format_summary,
        );
        let lines = vec![
            Line::from(""),
            Line::from(Span::styled(
                format!("{spinner} {summary}"),
                theme::loading_style(),
            )),
            Line::from(Span::styled(
                "Press q or Ctrl+C at any time to quit",
                theme::muted(),
            )),
        ];
        let loading = Paragraph::new(lines)
            .alignment(Alignment::Center)
            .block(block);
        frame.render_widget(loading, area);
        return;
    }

    if visible.is_empty() {
        let message = if state.sync_status == SyncStatus::Loading {
            "Syncing starred repositories from GitHub.com..."
        } else {
            "No repositories in this view."
        };
        let empty = Paragraph::new(message).style(theme::muted()).block(block);
        frame.render_widget(empty, area);
        return;
    }

    let page_start = page_info.range_start.saturating_sub(1);
    let page_end = page_info.range_end.min(visible.len());
    let show_markers = !state.selected_repo_ids.is_empty();
    let rows: Vec<Row> = visible[page_start..page_end]
        .iter()
        .map(|repo| {
            let stars = format_stars(repo.stargazer_count);
            let lang = repo.primary_language.as_deref().unwrap_or("-");
            let updated = repo
                .updated_at
                .get(..10)
                .unwrap_or(repo.updated_at.as_str());
            let name_cell = if show_markers {
                let mark = if state.selected_repo_ids.contains(&repo.id) {
                    "[x]"
                } else {
                    "[ ]"
                };
                Cell::from(format!("{mark} {}", repo.name_with_owner))
            } else {
                Cell::from(repo.name_with_owner.as_str())
            };
            Row::new(vec![
                name_cell,
                Cell::from(stars),
                Cell::from(lang),
                Cell::from(updated),
            ])
        })
        .collect();

    let widths = [
        Constraint::Min(24),
        Constraint::Length(8),
        Constraint::Length(14),
        Constraint::Length(12),
    ];

    let highlight = if focused {
        theme::highlight_focused()
    } else {
        theme::highlight_unfocused()
    };

    let mut table_state = TableState::default();
    let rel_selected = state
        .selected_repo
        .saturating_sub(page_start)
        .min(rows.len().saturating_sub(1));
    table_state.select(Some(rel_selected));

    let header = Row::new(vec!["Repository", "Stars", "Language", "Updated"]).style(theme::muted());
    let table = Table::new(rows, widths)
        .header(header)
        .block(block)
        .row_highlight_style(highlight)
        .highlight_symbol("▸ ");

    frame.render_stateful_widget(table, area, &mut table_state);
}

#[allow(clippy::cast_precision_loss)]
fn format_stars(count: u64) -> String {
    if count >= 1_000 {
        format!("{:.1}k", count as f64 / 1_000.0)
    } else {
        count.to_string()
    }
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::*;
    use crate::domain::{Repository, SyncPhase, SyncProgress};

    fn buffer_text(terminal: &Terminal<TestBackend>) -> String {
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect()
    }

    fn make_repo(i: usize) -> Repository {
        Repository {
            id: format!("R{i}"),
            name_with_owner: format!("org/repo-{i}"),
            description: None,
            stargazer_count: 100,
            primary_language: Some("Rust".to_owned()),
            updated_at: "2026-12-20T00:00:00Z".to_owned(),
            starred_at: "2026-12-20T00:00:00Z".to_owned(),
            url: format!("https://github.com/org/repo-{i}"),
            topics: Vec::new(),
            list_ids: Vec::new(),
        }
    }

    #[test]
    fn renders_initial_loading_state_and_preserves_data_on_refresh() {
        let mut state = AppState::new();
        state.sync_status = SyncStatus::Loading;
        state.has_synced_once = false;
        state.sync_progress = Some(SyncProgress {
            phase: SyncPhase::FetchingLists,
            lists_loaded: 3,
            lists_total: Some(10),
            repos_loaded: 0,
            repos_total: None,
        });

        let backend = TestBackend::new(70, 12);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal
            .draw(|f| render(f, f.area(), &state, &state.visible_repos()))
            .expect("draw loading");
        let loading_text = buffer_text(&terminal);
        assert!(loading_text.contains("Syncing Star Lists... 3/10"));

        // After first sync, manual refresh preserves existing repos
        state.has_synced_once = true;
        state.repos.push(make_repo(1));
        terminal
            .draw(|f| render(f, f.area(), &state, &state.visible_repos()))
            .expect("draw refresh");
        let refresh_text = buffer_text(&terminal);
        assert!(refresh_text.contains("org/repo-1"));
    }

    #[test]
    fn renders_dynamic_pagination_indicator_in_repos_border() {
        let mut state = AppState::new();
        for i in 1..=30 {
            state.repos.push(make_repo(i));
        }
        state.selected_repo = 10; // Page 2 when 10 visible rows

        // Height 13 -> inner table body rows = 13 - 3 = 10 -> 3 pages
        let backend = TestBackend::new(80, 13);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal
            .draw(|f| render(f, f.area(), &state, &state.visible_repos()))
            .expect("draw repos");
        let text = buffer_text(&terminal);
        assert!(text.contains("Page 2/3 · 11-20 of 30"));
        assert!(text.contains("org/repo-11"));
        assert!(!text.contains("org/repo-1 "));
    }
}

use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::text::Line;
use ratatui::widgets::{Cell, Paragraph, Row, Table, TableState};

use crate::app::{AppState, PaneFocus, SidebarEntry};
use crate::domain::{Repository, compute_pagination, format_page_indicator};
use crate::ui::theme::ThemePalette;

/// Renders the right-hand Repositories table for the active sidebar entry.
#[allow(clippy::too_many_lines)]
pub fn render(
    frame: &mut Frame,
    area: Rect,
    state: &AppState,
    visible: &[&Repository],
    palette: &ThemePalette,
) {
    let focused = state.focus == PaneFocus::Repos;
    let active_title = match state.active_sidebar_entry() {
        SidebarEntry::AllStars => format!(" All Stars ({}) ", visible.len()),
        SidebarEntry::Uncategorized => format!(" Uncategorized ({}) ", visible.len()),
        SidebarEntry::List(idx) => {
            if let Some(list) = state.lists.get(idx) {
                format!(" [{}] ({}) ", list.name, visible.len())
            } else {
                format!(" [List] ({}) ", visible.len())
            }
        }
    };

    let mut bottom_badges: Vec<String> = Vec::new();
    let is_dirty = state.active_list_is_dirty();
    if let Some(badge) = state.active_list_order_state().compact_badge() {
        if is_dirty {
            bottom_badges.push(format!("{badge} *Unsaved"));
        } else {
            bottom_badges.push(badge.to_owned());
        }
    } else if is_dirty {
        bottom_badges.push("*Unsaved".to_owned());
    }
    if state.filter_editing {
        bottom_badges.push(format!("[/{}_]", state.filter_query));
    } else if !state.filter_query.is_empty() {
        bottom_badges.push(format!("[/{}]", state.filter_query));
    }
    if !state.selected_repo_ids.is_empty() {
        bottom_badges.push(format!("[{} Selected]", state.selected_repo_ids.len()));
    }

    let visible_rows = usize::from(area.height.saturating_sub(3)).max(1);
    let page_info = compute_pagination(visible.len(), state.selected_repo, visible_rows);
    let joined_badges = bottom_badges.join(" ");
    let badge_width = if joined_badges.is_empty() {
        0
    } else {
        joined_badges.chars().count().saturating_add(2)
    };
    let available_right = usize::from(area.width)
        .saturating_sub(badge_width)
        .saturating_sub(4);

    let mut block = palette.rounded_block(&active_title, focused);
    if !joined_badges.is_empty() {
        block = block.title_bottom(Line::from(format!(" {joined_badges} ")).left_aligned());
    }
    if let Some(indicator) = format_page_indicator(&page_info, available_right) {
        block = block.title_bottom(Line::from(format!(" {indicator} ")).right_aligned());
    }

    if state.is_first_load_syncing() {
        frame.render_widget(block, area);
        return;
    }

    if visible.is_empty() {
        let empty = Paragraph::new("No repositories in this view.")
            .style(palette.muted())
            .wrap(ratatui::widgets::Wrap { trim: true })
            .block(block.padding(ratatui::widgets::Padding::horizontal(1)));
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
        palette.highlight_focused()
    } else {
        palette.highlight_unfocused()
    };

    let mut table_state = TableState::default();
    let rel_selected = state
        .selected_repo
        .saturating_sub(page_start)
        .min(rows.len().saturating_sub(1));
    table_state.select(Some(rel_selected));

    let header =
        Row::new(vec!["Repository", "Stars", "Language", "Updated"]).style(palette.muted());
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
    use crate::app::SyncStatus;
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
            .draw(|f| {
                render(
                    f,
                    f.area(),
                    &state,
                    &state.visible_repos(),
                    &crate::ui::theme::palette(state.theme),
                );
            })
            .expect("draw loading");
        let loading_text = buffer_text(&terminal);
        assert!(!loading_text.contains("Syncing Star Lists"));
        assert!(!loading_text.contains("No repositories in this view."));

        // After first sync, manual refresh preserves existing repos
        state.has_synced_once = true;
        state.repos.push(make_repo(1));
        terminal
            .draw(|f| {
                render(
                    f,
                    f.area(),
                    &state,
                    &state.visible_repos(),
                    &crate::ui::theme::palette(state.theme),
                );
            })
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
            .draw(|f| {
                render(
                    f,
                    f.area(),
                    &state,
                    &state.visible_repos(),
                    &crate::ui::theme::palette(state.theme),
                );
            })
            .expect("draw repos");
        let top = row_text(&terminal, 0);
        let bottom = row_text(&terminal, 12);
        let text = buffer_text(&terminal);
        assert!(!top.contains("Page"));
        assert!(bottom.contains("Page 2/3 · 11-20 of 30"));
        assert!(text.contains("org/repo-11"));
        assert!(!text.contains("org/repo-1 "));
    }

    fn row_text(terminal: &Terminal<TestBackend>, y: u16) -> String {
        let buf = terminal.backend().buffer();
        (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect()
    }

    #[test]
    fn top_border_shows_only_name_count_pagination_and_bottom_left_shows_badges() {
        use crate::domain::{ListOrderState, SortMode, StarList};

        let mut state = AppState::new();
        state.repos.push(make_repo(1));
        state.repos.push(make_repo(2));
        state.lists.push(StarList {
            id: "L1".to_owned(),
            name: "Rust TUI".to_owned(),
            description: None,
            is_private: false,
            repo_ids: vec!["R1".to_owned(), "R2".to_owned()],
        });
        state.selected_sidebar = 2; // L1

        let backend = TestBackend::new(80, 10);
        let mut terminal = Terminal::new(backend).expect("test backend");

        // Default GitHubOrder, no filter, no selection: clean top & bottom borders
        terminal
            .draw(|f| {
                render(
                    f,
                    f.area(),
                    &state,
                    &state.visible_repos(),
                    &crate::ui::theme::palette(state.theme),
                );
            })
            .expect("draw default");
        let top = row_text(&terminal, 0);
        let bottom = row_text(&terminal, 9);
        assert!(top.contains("[Rust TUI] (2)"));
        assert!(!top.contains("GitHub Order"));
        assert!(!bottom.contains("GitHub"));
        assert!(!bottom.contains("selected"));

        // Non-default sort + dirty + filter + selection -> bottom-left only
        state.list_orders.insert(
            "L1".to_owned(),
            ListOrderState::Sorted {
                mode: SortMode::Stars,
                reversed: false,
            },
        );
        state
            .staged_orders
            .insert("L1".to_owned(), vec!["R2".to_owned(), "R1".to_owned()]);
        state.filter_query = "repo".to_owned();
        state.selected_repo_ids.insert("R1".to_owned());

        terminal
            .draw(|f| {
                render(
                    f,
                    f.area(),
                    &state,
                    &state.visible_repos(),
                    &crate::ui::theme::palette(state.theme),
                );
            })
            .expect("draw badges");
        let top = row_text(&terminal, 0);
        let bottom = row_text(&terminal, 9);
        assert!(top.contains("[Rust TUI] (2)"));
        assert!(!top.contains("Stars"));
        assert!(!top.contains("[/repo]"));
        assert!(!top.contains("Selected"));
        assert!(bottom.contains("Stars ↓ *Unsaved"));
        assert!(bottom.contains("[/repo]"));
        assert!(bottom.contains("[1 Selected]"));

        // Narrow terminal with spaced-arrow sort badge (`Name A -> Z *Unsaved`) renders cleanly
        state.list_orders.insert(
            "L1".to_owned(),
            crate::domain::ListOrderState::Sorted {
                mode: crate::domain::SortMode::Name,
                reversed: false,
            },
        );
        let narrow_backend = TestBackend::new(40, 10);
        let mut narrow_term = Terminal::new(narrow_backend).expect("narrow backend");
        narrow_term
            .draw(|f| {
                render(
                    f,
                    f.area(),
                    &state,
                    &state.visible_repos(),
                    &crate::ui::theme::palette(state.theme),
                );
            })
            .expect("draw narrow badges");
        let narrow_bottom = row_text(&narrow_term, 9);
        assert!(narrow_bottom.contains("Name A -> Z *Unsaved"));
    }
}

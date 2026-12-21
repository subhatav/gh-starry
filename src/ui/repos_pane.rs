use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::widgets::{Block, Borders, Cell, Paragraph, Row, Table, TableState};

use crate::app::{AppState, PaneFocus, SidebarEntry, SyncStatus};
use crate::ui::theme;

/// Renders the right-hand Repositories table for the active sidebar entry.
#[allow(clippy::too_many_lines)]
pub fn render(frame: &mut Frame, area: Rect, state: &AppState) {
    let focused = state.focus == PaneFocus::Repos;
    let border_style = if focused {
        theme::border_focused()
    } else {
        theme::border_unfocused()
    };

    let visible = state.visible_repos();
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
    let active_title = match state.active_sidebar_entry() {
        SidebarEntry::AllStars => {
            format!(
                " All Stars ({}){filter_suffix}{selected_suffix} ",
                visible.len()
            )
        }
        SidebarEntry::Uncategorized => {
            format!(
                " Uncategorized ({}){filter_suffix}{selected_suffix} ",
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
                    " [{}] ({}){dirty_suffix}{filter_suffix}{selected_suffix} ",
                    list.name,
                    visible.len()
                )
            } else {
                format!(
                    " [List] ({}){filter_suffix}{selected_suffix} ",
                    visible.len()
                )
            }
        }
    };

    let block = Block::default()
        .title(active_title)
        .borders(Borders::ALL)
        .border_style(border_style);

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

    let show_markers = !state.selected_repo_ids.is_empty();
    let rows: Vec<Row> = visible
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
                format!("{mark} {}", repo.name_with_owner)
            } else {
                repo.name_with_owner.clone()
            };
            Row::new(vec![
                Cell::from(name_cell),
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
    table_state.select(Some(state.selected_repo));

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

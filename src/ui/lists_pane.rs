use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::text::Line;
use ratatui::widgets::{List, ListItem, ListState, Paragraph};

use crate::app::{AppState, PaneFocus, SidebarEntry};
use crate::ui::theme;

/// Renders the split left sidebar:
/// - Top compact box: built-in `Views` (`All Stars`, `Uncategorized`)
/// - Bottom scrollable box: user GitHub `Lists`
pub fn render(frame: &mut Frame, area: Rect, state: &AppState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(4), Constraint::Min(3)])
        .split(area);

    let sidebar_focused = state.focus == PaneFocus::Lists;
    let in_views = state.selected_sidebar < 2;

    let views_items = vec![
        ListItem::new(Line::from(format!(
            "All Stars ({})",
            state.entry_count(SidebarEntry::AllStars)
        ))),
        ListItem::new(Line::from(format!(
            "Uncategorized ({})",
            state.entry_count(SidebarEntry::Uncategorized)
        ))),
    ];

    let mut views_state = ListState::default();
    if in_views {
        views_state.select(Some(state.selected_sidebar));
    }

    let views_highlight = if sidebar_focused && in_views {
        theme::highlight_focused()
    } else {
        theme::highlight_unfocused()
    };

    let views_widget = List::new(views_items)
        .block(theme::rounded_block(" Views ", sidebar_focused && in_views))
        .highlight_style(views_highlight)
        .highlight_symbol("▸ ");
    frame.render_stateful_widget(views_widget, chunks[0], &mut views_state);

    let lists_title = format!(" Lists ({}) ", state.lists.len());
    let lists_block = theme::rounded_block(&lists_title, sidebar_focused && !in_views);

    if state.lists.is_empty() {
        let empty = Paragraph::new("No lists yet. Press 'n' to create one.")
            .style(theme::muted())
            .block(lists_block);
        frame.render_widget(empty, chunks[1]);
        return;
    }

    let list_items: Vec<ListItem> = state
        .lists
        .iter()
        .enumerate()
        .map(|(list_idx, list)| {
            let count = state.entry_count(SidebarEntry::List(list_idx));
            let dirty = if state.is_list_dirty(&list.id) {
                "* "
            } else {
                ""
            };
            ListItem::new(Line::from(format!("{dirty}{} ({count})", list.name)))
        })
        .collect();

    let mut lists_state = ListState::default();
    if !in_views {
        lists_state.select(Some(state.selected_sidebar.saturating_sub(2)));
    }

    let lists_highlight = if sidebar_focused && !in_views {
        theme::highlight_focused()
    } else {
        theme::highlight_unfocused()
    };

    let lists_widget = List::new(list_items)
        .block(lists_block)
        .highlight_style(lists_highlight)
        .highlight_symbol("▸ ");
    frame.render_stateful_widget(lists_widget, chunks[1], &mut lists_state);
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::*;
    use crate::domain::StarList;

    fn buffer_text(terminal: &Terminal<TestBackend>) -> String {
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect()
    }

    #[test]
    fn renders_split_views_and_empty_lists_hint() {
        let state = AppState::new();
        let backend = TestBackend::new(36, 12);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal
            .draw(|f| render(f, f.area(), &state))
            .expect("draw");
        let text = buffer_text(&terminal);
        assert!(text.contains("Views"));
        assert!(text.contains("All Stars (0)"));
        assert!(text.contains("Uncategorized (0)"));
        assert!(text.contains("Lists (0)"));
        assert!(text.contains("Press 'n'"));
    }

    #[test]
    fn renders_split_views_and_populated_lists() {
        let mut state = AppState::new();
        state.lists.push(StarList {
            id: "L1".to_owned(),
            name: "Rust Tools".to_owned(),
            description: None,
            repo_ids: vec!["R1".to_owned()],
        });
        state.selected_sidebar = 2;

        let backend = TestBackend::new(36, 12);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal
            .draw(|f| render(f, f.area(), &state))
            .expect("draw");
        let text = buffer_text(&terminal);
        assert!(text.contains("Views"));
        assert!(text.contains("Lists (1)"));
        assert!(text.contains("Rust Tools (1)"));
    }
}

use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::text::Line;
use ratatui::widgets::{HighlightSpacing, List, ListItem, ListState, Paragraph};

use crate::app::{AppState, PaneFocus, SidebarEntry};
use crate::domain::{compute_pagination, format_page_indicator};
use crate::ui::theme::ThemePalette;

/// Renders the split left sidebar:
/// - Top compact box: built-in `Views` (`All Stars`, `Uncategorized`)
/// - Bottom scrollable box: user GitHub `Lists`
pub fn render(frame: &mut Frame, area: Rect, state: &AppState, palette: &ThemePalette) {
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
        palette.highlight_focused()
    } else {
        palette.highlight_unfocused()
    };

    let views_widget = List::new(views_items)
        .block(palette.rounded_block(" Views ", sidebar_focused && in_views))
        .highlight_style(views_highlight)
        .highlight_symbol("▸ ")
        .highlight_spacing(HighlightSpacing::Always);
    frame.render_stateful_widget(views_widget, chunks[0], &mut views_state);

    let lists_title = format!(" Lists ({}) ", state.lists.len());
    let visible_rows = usize::from(chunks[1].height.saturating_sub(2)).max(1);
    let selected_list_idx = if in_views {
        0
    } else {
        state.selected_sidebar.saturating_sub(2)
    };
    let page_info = compute_pagination(state.lists.len(), selected_list_idx, visible_rows);
    let available_right = usize::from(chunks[1].width)
        .saturating_sub(lists_title.chars().count())
        .saturating_sub(4);

    let mut lists_block = palette.rounded_block(&lists_title, sidebar_focused && !in_views);
    if let Some(indicator) = format_page_indicator(&page_info, available_right) {
        lists_block = lists_block.title_top(Line::from(format!(" {indicator} ")).right_aligned());
    }

    if state.lists.is_empty() {
        if state.is_first_load_syncing() {
            frame.render_widget(lists_block, chunks[1]);
            return;
        }
        let empty = Paragraph::new("No lists yet. Press 'n' to create one.")
            .style(palette.muted())
            .wrap(ratatui::widgets::Wrap { trim: true })
            .block(lists_block.padding(ratatui::widgets::Padding::horizontal(1)));
        frame.render_widget(empty, chunks[1]);
        return;
    }

    let page_start = page_info.range_start.saturating_sub(1);
    let page_end = page_info.range_end.min(state.lists.len());
    let list_items: Vec<ListItem> = state.lists[page_start..page_end]
        .iter()
        .enumerate()
        .map(|(offset, list)| {
            let list_idx = page_start + offset;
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
        let rel = selected_list_idx
            .saturating_sub(page_start)
            .min(list_items.len().saturating_sub(1));
        lists_state.select(Some(rel));
    }

    let lists_highlight = if sidebar_focused && !in_views {
        palette.highlight_focused()
    } else {
        palette.highlight_unfocused()
    };

    let lists_widget = List::new(list_items)
        .block(lists_block)
        .highlight_style(lists_highlight)
        .highlight_symbol("▸ ")
        .highlight_spacing(HighlightSpacing::Always);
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
            .draw(|f| render(f, f.area(), &state, &crate::ui::theme::palette(state.theme)))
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
            is_private: false,
            repo_ids: vec!["R1".to_owned()],
        });
        state.selected_sidebar = 2;

        let backend = TestBackend::new(36, 12);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal
            .draw(|f| render(f, f.area(), &state, &crate::ui::theme::palette(state.theme)))
            .expect("draw");
        let text = buffer_text(&terminal);
        assert!(text.contains("Views"));
        assert!(text.contains("Lists (1)"));
        assert!(text.contains("Rust Tools (1)"));
    }

    #[test]
    fn renders_dynamic_pagination_indicator_and_recalculates_on_resize() {
        let mut state = AppState::new();
        for i in 1..=12 {
            state.lists.push(StarList {
                id: format!("L{i}"),
                name: format!("List {i}"),
                description: None,
                is_private: false,
                repo_ids: Vec::new(),
            });
        }
        state.selected_sidebar = 2; // List 1

        // Height 10 -> Views=4, Lists box=6, inner rows=4 -> 3 pages
        let backend = TestBackend::new(40, 10);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal
            .draw(|f| render(f, f.area(), &state, &crate::ui::theme::palette(state.theme)))
            .expect("draw");
        let text = buffer_text(&terminal);
        assert!(text.contains("Page 1/3 · 1-4 of 12"));

        // Taller terminal: Height 14 -> Views=4, Lists box=10, inner rows=8 -> 2 pages
        let backend_tall = TestBackend::new(40, 14);
        let mut terminal_tall = Terminal::new(backend_tall).expect("test backend");
        terminal_tall
            .draw(|f| render(f, f.area(), &state, &crate::ui::theme::palette(state.theme)))
            .expect("draw tall");
        let text_tall = buffer_text(&terminal_tall);
        assert!(text_tall.contains("Page 1/2 · 1-8 of 12"));
    }

    #[test]
    fn sidebar_alignment_remains_stable_across_focus_changes() {
        let mut state = AppState::new();
        state.lists.push(StarList {
            id: "L1".to_owned(),
            name: "Rust".to_owned(),
            description: None,
            is_private: false,
            repo_ids: Vec::new(),
        });

        let row_col = |s: &AppState, needle: &str| -> usize {
            let backend = TestBackend::new(32, 10);
            let mut terminal = Terminal::new(backend).expect("test backend");
            terminal
                .draw(|f| render(f, f.area(), s, &crate::ui::theme::palette(s.theme)))
                .expect("draw");
            let buf = terminal.backend().buffer();
            for y in 0..buf.area.height {
                let row: String = (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect();
                if let Some(pos) = row.find(needle) {
                    return row[..pos].chars().count();
                }
            }
            0
        };

        // Views focused
        state.focus = PaneFocus::Lists;
        state.selected_sidebar = 0;
        let views_col_in_views = row_col(&state, "All Stars");
        let list_col_in_views = row_col(&state, "Rust (0)");

        // Lists focused
        state.selected_sidebar = 2;
        let views_col_in_lists = row_col(&state, "All Stars");
        let list_col_in_lists = row_col(&state, "Rust (0)");

        // Repos focused
        state.focus = PaneFocus::Repos;
        let views_col_in_repos = row_col(&state, "All Stars");
        let list_col_in_repos = row_col(&state, "Rust (0)");

        assert!(views_col_in_views > 0);
        assert_eq!(views_col_in_views, views_col_in_lists);
        assert_eq!(views_col_in_views, views_col_in_repos);
        assert_eq!(list_col_in_views, list_col_in_lists);
        assert_eq!(list_col_in_views, list_col_in_repos);
    }
}

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState};

use crate::app::{AppState, PaneFocus, SidebarEntry};
use crate::ui::theme;

/// Renders the left Star Lists sidebar (`All Stars`, `Uncategorized`, separator, user lists).
pub fn render(frame: &mut Frame, area: Rect, state: &AppState) {
    let focused = state.focus == PaneFocus::Lists;
    let border_style = if focused {
        theme::border_focused()
    } else {
        theme::border_unfocused()
    };

    let entries = state.sidebar_entries();
    let mut items: Vec<ListItem> = Vec::with_capacity(entries.len() + 1);

    for (idx, entry) in entries.iter().enumerate() {
        if idx == 2 {
            items.push(ListItem::new(Line::from(Span::styled(
                "────────────────────",
                theme::muted(),
            ))));
        }
        let count = state.entry_count(*entry);
        let label = match *entry {
            SidebarEntry::AllStars => format!("All Stars ({count})"),
            SidebarEntry::Uncategorized => format!("Uncategorized ({count})"),
            SidebarEntry::List(list_idx) => {
                if let Some(list) = state.lists.get(list_idx) {
                    let dirty = if state.is_list_dirty(&list.id) {
                        "* "
                    } else {
                        ""
                    };
                    format!("{dirty}{} ({count})", list.name)
                } else {
                    format!("Unknown ({count})")
                }
            }
        };
        items.push(ListItem::new(Line::from(label)));
    }

    // Account for the separator row inserted at visual index 2 when selected_sidebar >= 2.
    let visual_selected = if state.selected_sidebar >= 2 {
        state.selected_sidebar + 1
    } else {
        state.selected_sidebar
    };

    let mut list_state = ListState::default();
    list_state.select(Some(visual_selected));

    let highlight = if focused {
        theme::highlight_focused()
    } else {
        theme::highlight_unfocused()
    };

    let title = format!(" Lists ({}) ", state.lists.len());
    let widget = List::new(items)
        .block(
            Block::default()
                .title(title)
                .borders(Borders::ALL)
                .border_style(border_style),
        )
        .highlight_style(highlight)
        .highlight_symbol("▸ ");

    frame.render_stateful_widget(widget, area, &mut list_state);
}

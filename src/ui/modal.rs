use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph};

use crate::app::{AppState, ModalState, TriState};
use crate::ui::theme;

/// Renders the active modal overlay centered over the TUI, if any.
#[allow(clippy::too_many_lines)]
pub fn render(frame: &mut Frame, state: &AppState) {
    match &state.modal {
        ModalState::None => {}
        ModalState::CreateList {
            name,
            validation_error,
        } => {
            render_text_input_modal(
                frame,
                " Create Star List ",
                "List name:",
                name,
                validation_error.as_deref(),
            );
        }
        ModalState::RenameList {
            original_name,
            name,
            validation_error,
            ..
        } => {
            let prompt = format!("Rename \"{original_name}\" to:");
            render_text_input_modal(
                frame,
                " Rename Star List ",
                &prompt,
                name,
                validation_error.as_deref(),
            );
        }
        ModalState::ConfirmDeleteList {
            list_name,
            repo_count,
            ..
        } => {
            let area = centered_rect(54, 9, frame.area());
            frame.render_widget(Clear, area);
            let lines = vec![
                Line::from(""),
                Line::from(format!(
                    "Delete Star List \"{list_name}\" ({repo_count} repo(s))?"
                )),
                Line::from(Span::styled(
                    "Repositories will NOT be unstarred.",
                    theme::muted(),
                )),
                Line::from(""),
                Line::from(vec![
                    Span::styled("[Enter] ", theme::error_style()),
                    Span::raw("Confirm Delete   "),
                    Span::styled("[Esc] ", theme::key_hint()),
                    Span::raw("Cancel"),
                ]),
            ];
            let widget = Paragraph::new(lines).block(
                Block::default()
                    .title(" Confirm Delete ")
                    .borders(Borders::ALL)
                    .border_style(theme::error_style()),
            );
            frame.render_widget(widget, area);
        }
        ModalState::ManageLists {
            target_repo_ids,
            entries,
            selected,
        } => {
            let height = u16::try_from(entries.len().saturating_add(6))
                .unwrap_or(18)
                .clamp(9, 22);
            let area = centered_rect(56, height, frame.area());
            frame.render_widget(Clear, area);

            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Min(3), Constraint::Length(2)])
                .margin(1)
                .split(area);

            let title = format!(" Manage Lists ({} repo(s)) ", target_repo_ids.len());
            let outer = Block::default()
                .title(title)
                .borders(Borders::ALL)
                .border_style(theme::modal_border());
            frame.render_widget(outer, area);

            let items: Vec<ListItem> = entries
                .iter()
                .map(|entry| {
                    let marker = match entry.state {
                        TriState::Checked => "[x]",
                        TriState::Indeterminate => "[-]",
                        TriState::Unchecked => "[ ]",
                    };
                    ListItem::new(Line::from(format!("{marker} {}", entry.list_name)))
                })
                .collect();

            let mut list_state = ListState::default();
            list_state.select(Some(*selected));

            let list = List::new(items)
                .highlight_style(theme::highlight_focused())
                .highlight_symbol("▸ ");
            frame.render_stateful_widget(list, chunks[0], &mut list_state);

            let hints = Paragraph::new(Line::from(vec![
                Span::styled("[j/k] ", theme::key_hint()),
                Span::raw("Nav  "),
                Span::styled("[Space] ", theme::key_hint()),
                Span::raw("Toggle  "),
                Span::styled("[Enter] ", theme::key_hint()),
                Span::raw("Save  "),
                Span::styled("[Esc] ", theme::key_hint()),
                Span::raw("Cancel"),
            ]));
            frame.render_widget(hints, chunks[1]);
        }
    }
}

fn render_text_input_modal(
    frame: &mut Frame,
    title: &str,
    prompt: &str,
    value: &str,
    validation_error: Option<&str>,
) {
    let area = centered_rect(54, 9, frame.area());
    frame.render_widget(Clear, area);

    let mut lines = vec![
        Line::from(Span::styled(prompt, theme::muted())),
        Line::from(format!("> {value}_")),
        Line::from(""),
    ];
    if let Some(err) = validation_error {
        lines.push(Line::from(Span::styled(err, theme::error_style())));
    } else {
        lines.push(Line::from(""));
    }
    lines.push(Line::from(vec![
        Span::styled("[Enter] ", theme::key_hint()),
        Span::raw("Confirm   "),
        Span::styled("[Esc] ", theme::key_hint()),
        Span::raw("Cancel"),
    ]));

    let widget = Paragraph::new(lines).block(
        Block::default()
            .title(title)
            .borders(Borders::ALL)
            .border_style(theme::modal_border()),
    );
    frame.render_widget(widget, area);
}

fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let w = width.min(area.width.saturating_sub(2));
    let h = height.min(area.height.saturating_sub(2));
    let x = area.x + area.width.saturating_sub(w) / 2;
    let y = area.y + area.height.saturating_sub(h) / 2;
    Rect::new(x, y, w, h)
}

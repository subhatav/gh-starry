use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap,
};

use super::{compute_modal_rect, compute_paragraph_modal_dims, render_paragraph_modal};
use crate::app::TriState;
use crate::ui::theme;

pub(super) fn render_manage_lists(
    frame: &mut Frame,
    target_count: usize,
    entries: &[crate::app::ListCheckbox],
    selected: usize,
) {
    let title = format!(" Manage Lists ({target_count} repo(s)) ");
    if entries.is_empty() {
        let lines = vec![
            Line::from(Span::styled(
                "No Star Lists yet. Press 'n' in Lists pane to create one.",
                theme::muted(),
            )),
            Line::from(""),
            Line::from(vec![
                Span::styled("[Esc/q] ", theme::key_hint()),
                Span::raw("Close"),
            ]),
        ];
        render_paragraph_modal(frame, &title, lines, theme::modal_border());
        return;
    }

    let hints_line = Line::from(vec![
        Span::styled("[j/k] ", theme::key_hint()),
        Span::raw("Nav  "),
        Span::styled("[Space] ", theme::key_hint()),
        Span::raw("Toggle  "),
        Span::styled("[Enter] ", theme::key_hint()),
        Span::raw("Save  "),
        Span::styled("[Esc] ", theme::key_hint()),
        Span::raw("Cancel"),
    ]);
    let longest_item = entries
        .iter()
        .map(|entry| entry.list_name.chars().count().saturating_add(6))
        .max()
        .unwrap_or(16);
    let hints_w = hints_line
        .spans
        .iter()
        .map(|s| s.content.chars().count())
        .sum::<usize>();
    let content_w = u16::try_from(longest_item.max(hints_w)).unwrap_or(u16::MAX);
    // entries + 1 blank separator + 1 hints row
    let content_h = u16::try_from(entries.len().saturating_add(2)).unwrap_or(u16::MAX);
    let dims = compute_modal_rect(&title, content_w, content_h, frame.area());

    frame.render_widget(Clear, dims.rect);
    let outer = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme::modal_border());
    frame.render_widget(outer, dims.rect);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .margin(1)
        .split(dims.rect);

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
    list_state.select(Some(selected));

    let list = List::new(items)
        .highlight_style(theme::highlight_focused())
        .highlight_symbol("▸ ");
    frame.render_stateful_widget(list, chunks[0], &mut list_state);
    frame.render_widget(Paragraph::new(hints_line), chunks[1]);
}

pub(super) fn render_export(
    frame: &mut Frame,
    scope: crate::export::ExportScope,
    format: crate::export::ExportFormat,
    path: &str,
    validation_error: Option<&str>,
) {
    let mut lines = vec![
        Line::from(vec![
            Span::styled("Scope  [Tab]:    ", theme::muted()),
            Span::raw(scope.label()),
        ]),
        Line::from(vec![
            Span::styled("Format [Up/Dn]:  ", theme::muted()),
            Span::raw(format.label()),
        ]),
        Line::from(""),
        Line::from(Span::styled("Output file path:", theme::muted())),
        Line::from(format!("> {path}_")),
    ];
    if let Some(err) = validation_error {
        lines.push(Line::from(Span::styled(err, theme::error_style())));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("[Enter] ", theme::success_style()),
        Span::raw("Export   "),
        Span::styled("[Esc] ", theme::key_hint()),
        Span::raw("Cancel"),
    ]));
    render_paragraph_modal(frame, " Export Star Lists ", lines, theme::modal_border());
}

pub(super) fn render_account_auth(
    frame: &mut Frame,
    viewer_login: Option<&str>,
    input: &str,
    is_onboarding: bool,
    validating: bool,
    dirty_warning: Option<usize>,
    error: Option<&str>,
) {
    let title = if is_onboarding {
        " Welcome to gh-starry — GitHub Authentication "
    } else {
        " Switch GitHub Account / Token "
    };
    let masked = "*".repeat(input.chars().count());
    let mut lines = Vec::new();
    if is_onboarding {
        lines.push(Line::from(
            "No GitHub token detected (GITHUB_TOKEN / GH_TOKEN / gh auth token).",
        ));
    } else if let Some(login) = viewer_login {
        lines.push(Line::from(vec![
            Span::styled("Current account: ", theme::muted()),
            Span::styled(format!("@{login}"), theme::key_hint()),
        ]));
    }
    lines.push(Line::from(Span::styled(
        "Paste a GitHub PAT (read:user / user scope) or run `gh auth login`.",
        theme::muted(),
    )));
    lines.push(Line::from(Span::styled(
        "Tokens are kept strictly in memory and never written to disk.",
        theme::muted(),
    )));
    if let Some(dirty_count) = dirty_warning {
        lines.push(Line::from(Span::styled(
            format!("WARNING: Switching accounts discards {dirty_count} unpushed list order(s)!"),
            theme::error_style(),
        )));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled("GitHub Token:", theme::muted())));
    lines.push(Line::from(format!("> {masked}_")));
    if validating {
        lines.push(Line::from(Span::styled(
            "Validating token against GitHub GraphQL...",
            theme::loading_style(),
        )));
    } else if let Some(err) = error {
        lines.push(Line::from(Span::styled(err, theme::error_style())));
    }
    lines.push(Line::from(""));
    let cancel_label = if is_onboarding { "Quit" } else { "Cancel" };
    lines.push(Line::from(vec![
        Span::styled("[Enter] ", theme::success_style()),
        Span::raw("Validate & Connect   "),
        Span::styled("[Esc] ", theme::key_hint()),
        Span::raw(cancel_label),
    ]));
    render_paragraph_modal(frame, title, lines, theme::modal_border());
}

#[allow(clippy::too_many_lines)]
pub(super) fn render_list_form_modal(
    frame: &mut Frame,
    mode: &crate::app::ListFormMode,
    name: &str,
    description: &str,
    is_private: bool,
    focused_field: crate::app::ListFormField,
    validation_error: Option<&str>,
) {
    let (title, header_line, submit_label) = match mode {
        crate::app::ListFormMode::Create => (
            " Create Star List ",
            "Create a new GitHub Star List".to_owned(),
            "Create",
        ),
        crate::app::ListFormMode::Edit { original_name, .. } => (
            " Edit Star List ",
            format!("Editing \"{original_name}\""),
            "Save",
        ),
    };
    let name_focused = focused_field == crate::app::ListFormField::Name;
    let desc_focused = focused_field == crate::app::ListFormField::Description;
    let privacy_focused = focused_field == crate::app::ListFormField::Privacy;

    let mut lines = vec![
        Line::from(Span::styled(header_line, theme::muted())),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                if name_focused {
                    "> Name:        "
                } else {
                    "  Name:        "
                },
                if name_focused {
                    theme::key_hint()
                } else {
                    theme::section_label()
                },
            ),
            Span::raw(name),
            Span::styled(if name_focused { "_" } else { "" }, theme::key_hint()),
        ]),
        Line::from(vec![
            Span::styled(
                if desc_focused {
                    "> Description: "
                } else {
                    "  Description: "
                },
                if desc_focused {
                    theme::key_hint()
                } else {
                    theme::section_label()
                },
            ),
            Span::raw(description),
            Span::styled(if desc_focused { "_" } else { "" }, theme::key_hint()),
        ]),
        Line::from(vec![
            Span::styled(
                if privacy_focused {
                    "> Visibility:  "
                } else {
                    "  Visibility:  "
                },
                if privacy_focused {
                    theme::key_hint()
                } else {
                    theme::section_label()
                },
            ),
            Span::styled(
                if is_private {
                    "[x] Private"
                } else {
                    "[ ] Public"
                },
                if privacy_focused {
                    theme::highlight_focused()
                } else {
                    theme::header_user()
                },
            ),
        ]),
        Line::from(""),
    ];

    if let Some(err) = validation_error {
        lines.push(Line::from(Span::styled(err, theme::error_style())));
    }
    lines.push(Line::from(Span::styled(
        format!("Tab/↑↓: Field · Space: Toggle Privacy · Enter: {submit_label} · Esc: Cancel"),
        theme::muted(),
    )));

    let dims = compute_paragraph_modal_dims(title, &lines, frame.area());
    frame.render_widget(Clear, dims.rect);
    let widget = Paragraph::new(lines).wrap(Wrap { trim: true }).block(
        Block::default()
            .title(title)
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(theme::modal_border()),
    );
    frame.render_widget(widget, dims.rect);
}

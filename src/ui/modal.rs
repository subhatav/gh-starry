use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Borders, Clear, Gauge, List, ListItem, ListState, Paragraph, Wrap,
};

use crate::app::{AppState, ModalState, TriState};
use crate::domain::SortMode;
use crate::ui::theme;

/// Pure computed modal geometry derived from content dimensions and terminal bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModalDimensions {
    pub rect: Rect,
    pub inner_width: u16,
    pub inner_height: u16,
    pub scrollable: bool,
}

/// Computes how many visual rows a single line of text occupies when wrapped
/// to `max_width` columns (minimum 1 row).
#[must_use]
pub fn wrapped_line_count(text: &str, max_width: u16) -> u16 {
    if max_width == 0 {
        return 1;
    }
    let char_count = text.chars().count();
    if char_count == 0 {
        return 1;
    }
    let width = usize::from(max_width);
    let rows = char_count.div_ceil(width);
    u16::try_from(rows).unwrap_or(u16::MAX).max(1)
}

/// Computes total visual rows for a slice of `Line`s when wrapped to `inner_width`.
#[must_use]
pub fn lines_wrapped_height(lines: &[Line<'_>], inner_width: u16) -> u16 {
    if inner_width == 0 {
        return u16::try_from(lines.len()).unwrap_or(u16::MAX);
    }
    let mut total: u16 = 0;
    for line in lines {
        let line_chars: usize = line
            .spans
            .iter()
            .map(|span| span.content.chars().count())
            .sum();
        let rows = if line_chars == 0 {
            1
        } else {
            let w = usize::from(inner_width);
            u16::try_from(line_chars.div_ceil(w))
                .unwrap_or(u16::MAX)
                .max(1)
        };
        total = total.saturating_add(rows);
    }
    total
}

/// Computes the maximum character width across a slice of `Line`s.
#[must_use]
fn max_line_width(lines: &[Line<'_>]) -> u16 {
    let max_chars = lines
        .iter()
        .map(|line| {
            line.spans
                .iter()
                .map(|span| span.content.chars().count())
                .sum::<usize>()
        })
        .max()
        .unwrap_or(0);
    u16::try_from(max_chars).unwrap_or(u16::MAX)
}

/// Computes a centered, dynamically sized modal `Rect` clamped cleanly to `terminal_area`.
///
/// `content_width` and `content_height` are inner content dimensions (excluding the 2-cell
/// border on each axis).
#[must_use]
pub fn compute_modal_rect(
    title: &str,
    content_width: u16,
    content_height: u16,
    terminal_area: Rect,
) -> ModalDimensions {
    let max_w = if terminal_area.width > 2 {
        terminal_area.width.saturating_sub(2)
    } else {
        terminal_area.width
    };
    let max_h = if terminal_area.height > 2 {
        terminal_area.height.saturating_sub(2)
    } else {
        terminal_area.height
    };

    let title_w = u16::try_from(title.chars().count()).unwrap_or(u16::MAX);
    // +2 for borders, +2 for breathing room around content/title
    let desired_w = content_width
        .max(title_w)
        .saturating_add(4)
        .max(24)
        .min(max_w);
    let desired_h = content_height.saturating_add(2).max(3).min(max_h);

    let x = terminal_area
        .x
        .saturating_add(terminal_area.width.saturating_sub(desired_w) / 2);
    let y = terminal_area
        .y
        .saturating_add(terminal_area.height.saturating_sub(desired_h) / 2);

    let rect = Rect::new(x, y, desired_w, desired_h);
    let inner_width = desired_w.saturating_sub(2);
    let inner_height = desired_h.saturating_sub(2);
    let scrollable = content_height > inner_height;

    ModalDimensions {
        rect,
        inner_width,
        inner_height,
        scrollable,
    }
}

/// Computes `ModalDimensions` for a paragraph-based modal whose lines wrap at the
/// clamped inner width.
#[must_use]
fn compute_paragraph_modal_dims(
    title: &str,
    lines: &[Line<'_>],
    terminal_area: Rect,
) -> ModalDimensions {
    let natural_w = max_line_width(lines);
    // First pass: determine clamped inner width
    let probe = compute_modal_rect(title, natural_w, 1, terminal_area);
    let wrapped_h = lines_wrapped_height(lines, probe.inner_width);
    compute_modal_rect(title, natural_w, wrapped_h, terminal_area)
}

/// Renders the active modal overlay centered over the TUI, if any.
pub fn render(frame: &mut Frame, state: &AppState) {
    match &state.modal {
        ModalState::None => {}
        ModalState::ListForm {
            mode,
            name,
            description,
            is_private,
            focused_field,
            validation_error,
        } => {
            render_list_form_modal(
                frame,
                mode,
                name,
                description,
                *is_private,
                *focused_field,
                validation_error.as_deref(),
            );
        }
        ModalState::ListDetail { scroll } => render_list_detail(frame, state, *scroll),
        ModalState::ConfirmDeleteList {
            list_name,
            repo_count,
            ..
        } => render_confirm_delete(frame, list_name, *repo_count),
        ModalState::ManageLists {
            target_repo_ids,
            entries,
            selected,
        } => render_manage_lists(frame, target_repo_ids.len(), entries, *selected),
        ModalState::SortPicker { selected } => render_sort_picker(frame, *selected),
        ModalState::ConfirmPush {
            list_name,
            moves,
            total_api_calls,
            ..
        } => render_confirm_push(frame, state, list_name, moves.len(), *total_api_calls),
        ModalState::PushInProgress(progress) => render_push_in_progress(frame, progress),
        ModalState::ConfirmQuit { dirty_count } => render_confirm_quit(frame, *dirty_count),
        ModalState::Export {
            scope,
            format,
            path,
            validation_error,
        } => render_export(frame, *scope, *format, path, validation_error.as_deref()),
        ModalState::AccountAuth {
            input,
            is_onboarding,
            validating,
            dirty_warning,
            error,
        } => render_account_auth(
            frame,
            state.viewer_login.as_deref(),
            input,
            *is_onboarding,
            *validating,
            *dirty_warning,
            error.as_deref(),
        ),
        ModalState::RepoDetail {
            scroll,
            width_pct,
            height_pct,
        } => render_repo_detail(frame, state, *scroll, *width_pct, *height_pct),
        ModalState::Help { scroll } => render_help_modal(frame, *scroll),
    }
}

fn render_paragraph_modal(
    frame: &mut Frame,
    title: &str,
    lines: Vec<Line<'_>>,
    border_style: ratatui::style::Style,
) {
    let dims = compute_paragraph_modal_dims(title, &lines, frame.area());
    frame.render_widget(Clear, dims.rect);
    let widget = Paragraph::new(lines).wrap(Wrap { trim: true }).block(
        Block::default()
            .title(title)
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(border_style),
    );
    frame.render_widget(widget, dims.rect);
}

fn render_confirm_delete(frame: &mut Frame, list_name: &str, repo_count: usize) {
    let lines = vec![
        Line::from(format!(
            "Delete Star List \"{list_name}\" ({repo_count} repo(s))?"
        )),
        Line::from(Span::styled(
            "Repositories will NOT be unstarred.",
            theme::muted(),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("[Enter/y] ", theme::error_style()),
            Span::raw("Confirm Delete   "),
            Span::styled("[Esc/n] ", theme::key_hint()),
            Span::raw("Cancel"),
        ]),
    ];
    render_paragraph_modal(frame, " Confirm Delete ", lines, theme::error_style());
}

fn render_manage_lists(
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

fn render_sort_picker(frame: &mut Frame, selected: usize) {
    let title = " Sort Star List ";
    let hints_line = Line::from(vec![
        Span::styled("[j/k] ", theme::key_hint()),
        Span::raw("Nav  "),
        Span::styled("[Enter] ", theme::key_hint()),
        Span::raw("Apply  "),
        Span::styled("[Esc] ", theme::key_hint()),
        Span::raw("Cancel"),
    ]);
    let longest_item = SortMode::ALL
        .iter()
        .map(|m| m.label().chars().count().saturating_add(4))
        .max()
        .unwrap_or(20);
    let hints_w = hints_line
        .spans
        .iter()
        .map(|s| s.content.chars().count())
        .sum::<usize>();
    let content_w = u16::try_from(longest_item.max(hints_w)).unwrap_or(u16::MAX);
    let content_h = u16::try_from(SortMode::ALL.len().saturating_add(2)).unwrap_or(u16::MAX);
    let dims = compute_modal_rect(title, content_w, content_h, frame.area());

    frame.render_widget(Clear, dims.rect);
    frame.render_widget(
        Block::default()
            .title(title)
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(theme::modal_border()),
        dims.rect,
    );
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .margin(1)
        .split(dims.rect);

    let items: Vec<ListItem> = SortMode::ALL
        .iter()
        .map(|m| ListItem::new(Line::from(m.label())))
        .collect();
    let mut list_state = ListState::default();
    list_state.select(Some(selected));
    let list = List::new(items)
        .highlight_style(theme::highlight_focused())
        .highlight_symbol("▸ ");
    frame.render_stateful_widget(list, chunks[0], &mut list_state);
    frame.render_widget(Paragraph::new(hints_line), chunks[1]);
}

fn render_confirm_push(
    frame: &mut Frame,
    state: &AppState,
    list_name: &str,
    moves_len: usize,
    total_api_calls: usize,
) {
    let rate_line = match &state.rate_limit {
        Some(rl) if total_api_calls >= rl.remaining as usize => Line::from(Span::styled(
            format!(
                "WARNING: {total_api_calls} calls >= remaining rate limit ({})",
                rl.remaining
            ),
            theme::error_style(),
        )),
        Some(rl) => Line::from(Span::styled(
            format!("Rate limit remaining: {}/{}", rl.remaining, rl.limit),
            theme::muted(),
        )),
        None => Line::from(Span::styled(
            "Rate limit remaining: unknown",
            theme::muted(),
        )),
    };
    let lines = vec![
        Line::from(format!("Push new order for [{list_name}] to GitHub.com?")),
        Line::from(format!(
            "{moves_len} repo(s) to move = {total_api_calls} API calls"
        )),
        rate_line,
        Line::from(""),
        Line::from(vec![
            Span::styled("[Enter/y] ", theme::success_style()),
            Span::raw("Confirm Push   "),
            Span::styled("[Esc/n] ", theme::key_hint()),
            Span::raw("Cancel"),
        ]),
    ];
    render_paragraph_modal(frame, " Confirm Push Order ", lines, theme::modal_border());
}

fn render_push_in_progress(frame: &mut Frame, progress: &crate::app::PushProgress) {
    let title = format!(" Pushing [{}] ", progress.list_name);
    let info_text = format!(
        "Moving ({}/{}): {}",
        progress.completed, progress.total, progress.current_repo
    );
    let info_w = u16::try_from(info_text.chars().count()).unwrap_or(u16::MAX);
    let probe = compute_modal_rect(&title, info_w, 5, frame.area());
    let info_rows = wrapped_line_count(&info_text, probe.inner_width);
    // info_rows + fixed 3-row Gauge widget height
    let dims = compute_modal_rect(&title, info_w, info_rows.saturating_add(3), frame.area());

    frame.render_widget(Clear, dims.rect);
    frame.render_widget(
        Block::default()
            .title(title)
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(theme::loading_style()),
        dims.rect,
    );
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(3)])
        .margin(1)
        .split(dims.rect);

    let info = Paragraph::new(info_text).wrap(Wrap { trim: true });
    frame.render_widget(info, chunks[0]);

    #[allow(clippy::cast_precision_loss)]
    let ratio = if progress.total == 0 {
        1.0
    } else {
        (progress.completed as f64 / progress.total as f64).clamp(0.0, 1.0)
    };
    let gauge = Gauge::default()
        .gauge_style(theme::loading_style())
        .ratio(ratio)
        .label(format!("{}/{}", progress.completed, progress.total));
    frame.render_widget(gauge, chunks[1]);
}

fn render_confirm_quit(frame: &mut Frame, dirty_count: usize) {
    let lines = vec![
        Line::from(format!(
            "You have {dirty_count} Star List(s) with unpushed local order."
        )),
        Line::from(Span::styled(
            "Quitting now will discard all unpushed reorders.",
            theme::muted(),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("[Enter/y] ", theme::error_style()),
            Span::raw("Discard & Quit   "),
            Span::styled("[Esc/n] ", theme::key_hint()),
            Span::raw("Stay"),
        ]),
    ];
    render_paragraph_modal(
        frame,
        " Unsaved Order Changes ",
        lines,
        theme::error_style(),
    );
}

fn render_export(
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

fn render_account_auth(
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

struct HelpEntry {
    keys: &'static str,
    description: &'static str,
}

struct HelpSection {
    title: &'static str,
    entries: &'static [HelpEntry],
}

const HELP_SECTIONS: &[HelpSection] = &[
    HelpSection {
        title: "Navigation",
        entries: &[
            HelpEntry {
                keys: "j/k, Up/Down",
                description: "Move selection (case-insensitive)",
            },
            HelpEntry {
                keys: "PgUp / PgDn, Ctrl+u / Ctrl+d",
                description: "Jump up / down one visible page",
            },
            HelpEntry {
                keys: "Tab, h/l",
                description: "Switch focus between Lists & Repos",
            },
            HelpEntry {
                keys: "[ / ]",
                description: "Shrink / widen sidebar split",
            },
            HelpEntry {
                keys: "Enter / i",
                description: "Open List Details (Lists) or Repo Details (Repos)",
            },
            HelpEntry {
                keys: "[/], -/+, 0",
                description: "Resize / reset Repo Details modal width & height",
            },
            HelpEntry {
                keys: "/",
                description: "Fuzzy filter (name, desc, topics, lang)",
            },
            HelpEntry {
                keys: "Esc",
                description: "Clear filter or multi-select",
            },
        ],
    },
    HelpSection {
        title: "Organizing Star Lists",
        entries: &[
            HelpEntry {
                keys: "n / c / d",
                description: "Create / Edit / Delete Star List (Lists pane)",
            },
            HelpEntry {
                keys: "Space",
                description: "Toggle multi-select on repos (Repos pane)",
            },
            HelpEntry {
                keys: "m",
                description: "Manage Lists modal (single or batch)",
            },
        ],
    },
    HelpSection {
        title: "Sorting & Pushing Order",
        entries: &[
            HelpEntry {
                keys: "s / v",
                description: "Sort Picker / Reverse list order (staged)",
            },
            HelpEntry {
                keys: theme::reorder_help_keys(),
                description: "Move repo up / down (staged)",
            },
            HelpEntry {
                keys: "z / p",
                description: "Reset staged order / Push order to GitHub.com",
            },
        ],
    },
    HelpSection {
        title: "Account & Utilities",
        entries: &[
            HelpEntry {
                keys: "a",
                description: "Switch GitHub Account / Token (in-memory)",
            },
            HelpEntry {
                keys: "e / o / r / ? / q",
                description: "Export / Open browser / Sync / Help / Quit",
            },
        ],
    },
];

fn build_help_lines() -> Vec<Line<'static>> {
    const INDENT: &str = "  ";
    const GUTTER: usize = 2;

    let max_key_width = HELP_SECTIONS
        .iter()
        .flat_map(|section| section.entries.iter())
        .map(|entry| Span::raw(entry.keys).width())
        .max()
        .unwrap_or(0);

    let mut lines = Vec::new();
    for (idx, section) in HELP_SECTIONS.iter().enumerate() {
        if idx > 0 {
            lines.push(Line::from(""));
        }
        lines.push(Line::from(Span::styled(
            section.title,
            theme::modal_border(),
        )));
        for entry in section.entries {
            let key_width = Span::raw(entry.keys).width();
            let pad = max_key_width.saturating_sub(key_width) + GUTTER;
            lines.push(Line::from(vec![
                Span::raw(INDENT),
                Span::styled(entry.keys, theme::key_hint()),
                Span::raw(" ".repeat(pad)),
                Span::raw(entry.description),
            ]));
        }
    }
    lines
}

fn render_help_modal(frame: &mut Frame, scroll: u16) {
    let lines = build_help_lines();

    let base_title = " Help (? or Esc to close) ";
    let dims = compute_paragraph_modal_dims(base_title, &lines, frame.area());
    let total_rows = lines_wrapped_height(&lines, dims.inner_width);
    let max_scroll = total_rows.saturating_sub(dims.inner_height);
    let clamped_scroll = scroll.min(max_scroll);

    let title = if dims.scrollable {
        " Help ([j/k] Scroll, Esc to close) "
    } else {
        base_title
    };

    frame.render_widget(Clear, dims.rect);
    let widget = Paragraph::new(lines)
        .wrap(Wrap { trim: true })
        .scroll((clamped_scroll, 0))
        .block(
            Block::default()
                .title(title)
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(theme::modal_border()),
        );
    frame.render_widget(widget, dims.rect);
}

#[allow(clippy::too_many_lines)]
fn render_list_form_modal(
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

fn render_list_detail(frame: &mut Frame, state: &AppState, scroll: u16) {
    let (name, description, privacy_label, repo_count) = match state.active_sidebar_entry() {
        crate::app::SidebarEntry::AllStars => (
            "All Starred",
            "All your starred GitHub repositories",
            None,
            state.repos.len(),
        ),
        crate::app::SidebarEntry::Uncategorized => (
            "Uncategorized",
            "Starred repositories not assigned to any Star List",
            None,
            state.repos.iter().filter(|r| r.list_ids.is_empty()).count(),
        ),
        crate::app::SidebarEntry::List(idx) => {
            let Some(list) = state.lists.get(idx) else {
                return;
            };
            let desc = list
                .description
                .as_deref()
                .filter(|s| !s.is_empty())
                .unwrap_or("No description");
            let privacy = if list.is_private { "Private" } else { "Public" };
            (list.name.as_str(), desc, Some(privacy), list.repo_ids.len())
        }
    };

    let mut badge_spans = vec![Span::styled(
        format!(" Repos: {repo_count} "),
        theme::badge_stars(),
    )];
    if let Some(privacy) = privacy_label {
        badge_spans.push(Span::raw(" "));
        badge_spans.push(Span::styled(format!(" {privacy} "), theme::badge_list()));
    }

    let desc_style = if description == "No description" {
        theme::muted()
    } else {
        ratatui::style::Style::default()
    };

    let lines = vec![
        Line::from(Span::styled(name, theme::header_title())),
        Line::from(badge_spans),
        Line::from(""),
        Line::from(Span::styled("Description", theme::section_label())),
        Line::from(Span::styled(description, desc_style)),
        Line::from(""),
        Line::from(vec![
            Span::styled("[j/k] ", theme::key_hint()),
            Span::raw("Scroll  "),
            Span::styled("[Esc/q/Enter/i] ", theme::key_hint()),
            Span::raw("Close"),
        ]),
    ];

    let title = " List Details ";
    let dims = compute_paragraph_modal_dims(title, &lines, frame.area());
    let total_rows = lines_wrapped_height(&lines, dims.inner_width);
    let max_scroll = total_rows.saturating_sub(dims.inner_height);
    let clamped_scroll = scroll.min(max_scroll);

    frame.render_widget(Clear, dims.rect);
    let widget = Paragraph::new(lines)
        .wrap(Wrap { trim: true })
        .scroll((clamped_scroll, 0))
        .block(
            Block::default()
                .title(title)
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(theme::modal_border()),
        );
    frame.render_widget(widget, dims.rect);
}

/// Computes a centered Repo Detail modal `Rect` sized by `width_pct` (35..=95) and optional
/// `height_pct` (25..=95; `None` = compact content-fit height capped at 65% of terminal height),
/// clamped safely so tiny terminals never panic or collapse.
#[must_use]
pub fn compute_detail_modal_rect(
    area: Rect,
    width_pct: u16,
    height_pct: Option<u16>,
    content_rows: u16,
) -> Rect {
    let w_pct = width_pct.clamp(
        crate::app::state::MIN_REPO_DETAIL_WIDTH_PCT,
        crate::app::state::MAX_REPO_DETAIL_WIDTH_PCT,
    );
    let raw_w = (u32::from(area.width) * u32::from(w_pct)) / 100;
    let min_w = area.width.min(24);
    let width = u16::try_from(raw_w)
        .unwrap_or(area.width)
        .clamp(min_w, area.width);

    let min_h = area.height.min(10);
    let height = if let Some(h_pct) = height_pct {
        let clamped_h_pct = h_pct.clamp(
            crate::app::state::MIN_REPO_DETAIL_HEIGHT_PCT,
            crate::app::state::MAX_REPO_DETAIL_HEIGHT_PCT,
        );
        let raw_h = (u32::from(area.height) * u32::from(clamped_h_pct)) / 100;
        u16::try_from(raw_h)
            .unwrap_or(area.height)
            .clamp(min_h, area.height)
    } else {
        let raw_max_h = (u32::from(area.height) * 65) / 100;
        let max_default_h = u16::try_from(raw_max_h)
            .unwrap_or(area.height)
            .clamp(min_h, area.height);
        content_rows.saturating_add(3).clamp(min_h, max_default_h)
    };

    let x = area.x.saturating_add(area.width.saturating_sub(width) / 2);
    let y = area
        .y
        .saturating_add(area.height.saturating_sub(height) / 2);
    Rect {
        x,
        y,
        width,
        height,
    }
}

fn build_repo_detail_lines<'a>(
    repo: &'a crate::domain::Repository,
    list_names: &[&'a str],
) -> Vec<Line<'a>> {
    let desc = repo
        .description
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or("No description.");

    let mut badge_spans = vec![Span::styled(
        format!(" Stars: {} ", repo.stargazer_count),
        theme::badge_stars(),
    )];
    if let Some(lang) = repo.primary_language.as_deref().filter(|s| !s.is_empty()) {
        badge_spans.push(Span::raw(" "));
        badge_spans.push(Span::styled(format!(" {lang} "), theme::badge_language()));
    }

    let mut lines: Vec<Line<'a>> = vec![
        Line::from(Span::styled(&repo.name_with_owner, theme::header_title())),
        Line::from(badge_spans),
        Line::from(vec![
            Span::styled("URL: ", theme::muted()),
            Span::styled(&repo.url, theme::key_hint()),
        ]),
        Line::from(""),
    ];

    let mut list_spans = vec![Span::styled("Lists: ", theme::section_label())];
    if list_names.is_empty() {
        list_spans.push(Span::styled("Uncategorized", theme::muted()));
    } else {
        for (idx, name) in list_names.iter().enumerate() {
            if idx > 0 {
                list_spans.push(Span::raw(" "));
            }
            list_spans.push(Span::styled(format!(" {name} "), theme::badge_list()));
        }
    }
    lines.push(Line::from(list_spans));

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Description",
        theme::section_label(),
    )));
    lines.push(Line::from(desc));
    lines
}

fn render_repo_detail(
    frame: &mut Frame,
    state: &AppState,
    scroll: u16,
    width_pct: u16,
    height_pct: Option<u16>,
) {
    let Some(repo) = state.selected_repository() else {
        return;
    };

    let list_names = state.list_names_for_repo(repo);
    let lines = build_repo_detail_lines(repo, &list_names);

    let probe_rect = compute_detail_modal_rect(frame.area(), width_pct, height_pct, 1);
    let probe_inner_w = probe_rect.width.saturating_sub(2).max(1);
    let total_rows = lines_wrapped_height(&lines, probe_inner_w);
    let rect = compute_detail_modal_rect(frame.area(), width_pct, height_pct, total_rows);

    // Reserve 2 rows for borders + 1 row for pinned footer
    let body_height = rect.height.saturating_sub(3).max(1);
    let max_scroll = total_rows.saturating_sub(body_height);
    let clamped_scroll = scroll.min(max_scroll);

    let size_label = match height_pct {
        Some(h) => format!("{width_pct}%×{h}%"),
        None => format!("{width_pct}%×fit"),
    };
    let scroll_cue = if max_scroll > 0 {
        let up = if clamped_scroll > 0 { "↑" } else { " " };
        let down = if clamped_scroll < max_scroll {
            "↓"
        } else {
            " "
        };
        format!(
            " {up}{down} {}/{} · {size_label} ",
            clamped_scroll.saturating_add(1),
            max_scroll.saturating_add(1),
        )
    } else {
        format!(" {size_label} ")
    };

    let block = Block::default()
        .title(" Repository Details ")
        .title_top(Line::from(Span::styled(scroll_cue, theme::muted())).right_aligned())
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme::modal_border());

    frame.render_widget(Clear, rect);
    let inner = block.inner(rect);
    frame.render_widget(block, rect);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(inner);

    let body = Paragraph::new(lines)
        .wrap(Wrap { trim: true })
        .scroll((clamped_scroll, 0));
    frame.render_widget(body, chunks[0]);

    let footer = Paragraph::new(Line::from(vec![
        Span::styled("[j/k] ", theme::key_hint()),
        Span::raw("Scroll  "),
        Span::styled("[ / ] ", theme::key_hint()),
        Span::raw("Width  "),
        Span::styled("[-/+] ", theme::key_hint()),
        Span::raw("Height  "),
        Span::styled("[0] ", theme::key_hint()),
        Span::raw("Reset  "),
        Span::styled("[Esc/q] ", theme::key_hint()),
        Span::raw("Close"),
    ]));
    frame.render_widget(footer, chunks[1]);
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::*;
    use crate::app::{ListCheckbox, PushProgress};
    use crate::domain::{RateLimit, Repository, StarList};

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
    fn compute_modal_rect_clamps_to_terminal_bounds_and_marks_scrollable() {
        let small = Rect::new(0, 0, 60, 16);
        let dims = compute_modal_rect(" Help ", 100, 30, small);
        assert!(dims.rect.width <= 58);
        assert!(dims.rect.height <= 14);
        assert!(dims.scrollable);

        let large = Rect::new(0, 0, 160, 50);
        let snug = compute_modal_rect(" Short ", 30, 4, large);
        assert_eq!(snug.rect.height, 6);
        assert!(!snug.scrollable);
    }

    #[test]
    fn wrapped_line_count_handles_zero_and_long_lines() {
        assert_eq!(wrapped_line_count("", 20), 1);
        assert_eq!(wrapped_line_count("hello", 0), 1);
        assert_eq!(wrapped_line_count("1234567890", 5), 2);
        assert_eq!(wrapped_line_count("12345678901", 5), 3);
    }

    #[test]
    fn repo_detail_modal_renders_all_metadata_fields() {
        let mut state = AppState::new();
        state.lists.push(StarList {
            id: "L1".to_owned(),
            name: "Rust".to_owned(),
            description: None,
            is_private: false,
            repo_ids: vec!["R1".to_owned()],
        });
        state.repos.push(Repository {
            id: "R1".to_owned(),
            name_with_owner: "ratatui/ratatui".to_owned(),
            description: Some("A Rust crate for cooking up terminal user interfaces.".to_owned()),
            url: "https://github.com/ratatui/ratatui".to_owned(),
            stargazer_count: 12345,
            primary_language: Some("Rust".to_owned()),
            topics: vec!["tui".to_owned(), "terminal".to_owned()],
            updated_at: "2026-12-21T00:00:00Z".to_owned(),
            starred_at: "2026-12-20T00:00:00Z".to_owned(),
            list_ids: vec!["L1".to_owned()],
        });
        state.modal = ModalState::RepoDetail {
            scroll: 0,
            width_pct: crate::app::state::DEFAULT_REPO_DETAIL_WIDTH_PCT,
            height_pct: None,
        };

        let backend = TestBackend::new(90, 26);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal.draw(|f| render(f, &state)).expect("draw");
        let text = buffer_text(&terminal);

        assert!(text.contains("Repository Details"));
        assert!(text.contains("ratatui/ratatui"));
        assert!(text.contains("12345"));
        assert!(text.contains("Rust"));
        assert!(!text.contains("#tui"));
        assert!(!text.contains("#terminal"));
        assert!(text.contains("https://github.com/ratatui/ratatui"));
        assert!(text.contains("[-/+]"));
        assert!(text.contains("[ / ]"));
    }

    #[test]
    fn repo_detail_modal_clamps_safely_on_tiny_and_large_terminals() {
        let tiny = Rect::new(0, 0, 40, 12);
        let rect_tiny = compute_detail_modal_rect(tiny, 58, None, 8);
        assert!(rect_tiny.width <= tiny.width);
        assert!(rect_tiny.height <= tiny.height);
        assert!(rect_tiny.x + rect_tiny.width <= tiny.width);
        assert!(rect_tiny.y + rect_tiny.height <= tiny.height);

        let large = Rect::new(0, 0, 200, 60);
        let rect_default = compute_detail_modal_rect(large, 58, None, 8);
        assert_eq!(rect_default.width, 116); // 58% of 200
        assert_eq!(rect_default.height, 11); // 8 + 3 content-fit

        let rect_max = compute_detail_modal_rect(large, 150, Some(150), 8);
        assert!(rect_max.width <= large.width);
        assert!(rect_max.height <= large.height);
    }

    #[test]
    fn list_detail_modal_renders_star_list_and_all_starred() {
        let mut state = AppState::new();
        state.lists.push(StarList {
            id: "L1".to_owned(),
            name: "Rust TUI".to_owned(),
            description: Some("Terminal UI crates in Rust".to_owned()),
            is_private: true,
            repo_ids: vec!["R1".to_owned()],
        });
        state.repos.push(Repository {
            id: "R1".to_owned(),
            name_with_owner: "ratatui/ratatui".to_owned(),
            description: None,
            url: "https://github.com/ratatui/ratatui".to_owned(),
            stargazer_count: 10,
            primary_language: None,
            topics: Vec::new(),
            updated_at: String::new(),
            starred_at: String::new(),
            list_ids: vec!["L1".to_owned()],
        });

        // Virtual All Starred (sidebar index 0)
        state.selected_sidebar = 0;
        state.modal = ModalState::ListDetail { scroll: 0 };
        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal.draw(|f| render(f, &state)).expect("draw");
        let text = buffer_text(&terminal);
        assert!(text.contains("List Details"));
        assert!(text.contains("All Starred"));
        assert!(text.contains("All your starred GitHub repositories"));
        assert!(text.contains("Repos: 1"));

        // User Star List (sidebar index 2)
        state.selected_sidebar = 2;
        terminal.draw(|f| render(f, &state)).expect("draw");
        let text = buffer_text(&terminal);
        assert!(text.contains("Rust TUI"));
        assert!(text.contains("Terminal UI crates in Rust"));
        assert!(text.contains("Private"));
    }

    #[test]
    fn unified_list_form_renders_create_and_edit_modes() {
        let mut state = AppState::new();
        state.modal = ModalState::ListForm {
            mode: crate::app::ListFormMode::Create,
            name: "Tools".to_owned(),
            description: "Handy CLI".to_owned(),
            is_private: false,
            focused_field: crate::app::ListFormField::Name,
            validation_error: None,
        };
        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal.draw(|f| render(f, &state)).expect("draw");
        let text = buffer_text(&terminal);
        assert!(text.contains("Create Star List"));
        assert!(text.contains("Tools"));
        assert!(text.contains("Handy CLI"));
        assert!(text.contains("[ ] Public"));
    }

    #[test]
    fn manage_lists_modal_handles_empty_short_and_overflowing_lists() {
        // 0 lists
        let mut state = AppState::new();
        state.modal = ModalState::ManageLists {
            target_repo_ids: vec!["R1".to_owned()],
            entries: Vec::new(),
            selected: 0,
        };
        let backend = TestBackend::new(60, 16);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal.draw(|f| render(f, &state)).expect("draw");
        assert!(buffer_text(&terminal).contains("No Star Lists yet"));

        // 30 lists on 60x16 terminal
        let entries: Vec<ListCheckbox> = (0..30)
            .map(|i| ListCheckbox {
                list_id: format!("L{i}"),
                list_name: format!("Star List Number {i}"),
                state: TriState::Unchecked,
            })
            .collect();
        state.modal = ModalState::ManageLists {
            target_repo_ids: vec!["R1".to_owned()],
            entries,
            selected: 25,
        };
        terminal.draw(|f| render(f, &state)).expect("draw");
        let text = buffer_text(&terminal);
        assert!(text.contains("Star List Number 25"));
        assert!(text.contains("Save"));
    }

    #[test]
    fn help_modal_alignment_title_and_sidebar_wording() {
        let lines = build_help_lines();
        let mut description_cols = Vec::new();
        let mut full_text = String::new();

        for line in &lines {
            let row_text: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
            full_text.push_str(&row_text);
            full_text.push('\n');

            // Shortcut rows have 4 spans: indent, keys, padding, description.
            if line.spans.len() == 4 {
                let prefix_width =
                    line.spans[0].width() + line.spans[1].width() + line.spans[2].width();
                assert!(
                    line.spans[2].width() >= 2,
                    "expected >= 2 spaces gutter for row {row_text:?}"
                );
                description_cols.push(prefix_width);
            }
        }

        assert_ne!(description_cols, [] as [usize; 0]);
        let expected_col = description_cols[0];
        assert!(
            description_cols.iter().all(|&col| col == expected_col),
            "all Help modal descriptions must align at column {expected_col}, got {description_cols:?}"
        );

        assert!(full_text.contains("Shrink / widen sidebar split"));
        assert!(!full_text.contains("left sidebar"));

        let mut state = AppState::new();
        state.modal = ModalState::Help { scroll: 0 };
        for (w, h) in [(60, 20), (80, 24), (140, 40)] {
            let backend = TestBackend::new(w, h);
            let mut terminal = Terminal::new(backend).expect("test backend");
            terminal.draw(|f| render(f, &state)).expect("draw");
            let text = buffer_text(&terminal);
            assert!(text.contains("Help ("));
            assert!(!text.contains("gh-starry"));
        }
    }

    #[test]
    fn confirm_push_and_help_and_push_progress_render_cleanly_across_sizes() {
        let mut state = AppState::new();
        state.rate_limit = Some(RateLimit {
            limit: 5000,
            remaining: 5,
            reset_at: "2026-12-21T12:00:00Z".to_owned(),
        });
        state.modal = ModalState::ConfirmPush {
            list_id: "L1".to_owned(),
            list_name: "Very Long Star List Name For Dynamic Wrapping".to_owned(),
            moves: vec!["R1".to_owned(), "R2".to_owned(), "R3".to_owned()],
            total_api_calls: 6,
        };

        for (w, h) in [(60, 16), (100, 30), (160, 50)] {
            let backend = TestBackend::new(w, h);
            let mut terminal = Terminal::new(backend).expect("test backend");
            terminal.draw(|f| render(f, &state)).expect("draw");
            let text = buffer_text(&terminal);
            assert!(text.contains("WARNING"));
            assert!(text.contains("Confirm Push"));
        }

        state.modal = ModalState::Help { scroll: 6 };
        let backend = TestBackend::new(60, 16);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal.draw(|f| render(f, &state)).expect("draw");
        let help_text = buffer_text(&terminal);
        assert!(help_text.contains("Scroll"));
        assert!(!help_text.contains("gh-starry"));

        state.modal = ModalState::PushInProgress(PushProgress {
            list_id: "L1".to_owned(),
            list_name: "Rust".to_owned(),
            completed: 1,
            total: 3,
            current_repo: "ratatui/ratatui".to_owned(),
        });
        terminal.draw(|f| render(f, &state)).expect("draw");
        assert!(buffer_text(&terminal).contains("ratatui/ratatui"));
    }
}

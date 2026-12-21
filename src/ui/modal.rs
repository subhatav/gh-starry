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
            let title = " Confirm Delete ";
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
            let dims = compute_paragraph_modal_dims(title, &lines, frame.area());
            frame.render_widget(Clear, dims.rect);
            let widget = Paragraph::new(lines).wrap(Wrap { trim: true }).block(
                Block::default()
                    .title(title)
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(theme::error_style()),
            );
            frame.render_widget(widget, dims.rect);
        }
        ModalState::ManageLists {
            target_repo_ids,
            entries,
            selected,
        } => {
            let title = format!(" Manage Lists ({} repo(s)) ", target_repo_ids.len());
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
                let dims = compute_paragraph_modal_dims(&title, &lines, frame.area());
                frame.render_widget(Clear, dims.rect);
                let widget = Paragraph::new(lines).wrap(Wrap { trim: true }).block(
                    Block::default()
                        .title(title)
                        .borders(Borders::ALL)
                        .border_type(BorderType::Rounded)
                        .border_style(theme::modal_border()),
                );
                frame.render_widget(widget, dims.rect);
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
            list_state.select(Some(*selected));

            let list = List::new(items)
                .highlight_style(theme::highlight_focused())
                .highlight_symbol("▸ ");
            frame.render_stateful_widget(list, chunks[0], &mut list_state);
            frame.render_widget(Paragraph::new(hints_line), chunks[1]);
        }
        ModalState::SortPicker { selected } => {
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
            let content_h =
                u16::try_from(SortMode::ALL.len().saturating_add(2)).unwrap_or(u16::MAX);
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
            list_state.select(Some(*selected));
            let list = List::new(items)
                .highlight_style(theme::highlight_focused())
                .highlight_symbol("▸ ");
            frame.render_stateful_widget(list, chunks[0], &mut list_state);
            frame.render_widget(Paragraph::new(hints_line), chunks[1]);
        }
        ModalState::ConfirmPush {
            list_name,
            moves,
            total_api_calls,
            ..
        } => {
            let title = " Confirm Push Order ";
            let rate_line = match &state.rate_limit {
                Some(rl) if *total_api_calls >= rl.remaining as usize => Line::from(Span::styled(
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
                    "{} repo(s) to move = {total_api_calls} API calls",
                    moves.len()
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
        ModalState::PushInProgress(progress) => {
            let title = format!(" Pushing [{}] ", progress.list_name);
            let info_text = format!(
                "Moving ({}/{}): {}",
                progress.completed, progress.total, progress.current_repo
            );
            let info_w = u16::try_from(info_text.chars().count()).unwrap_or(u16::MAX);
            let probe = compute_modal_rect(&title, info_w, 5, frame.area());
            let info_rows = wrapped_line_count(&info_text, probe.inner_width);
            // info_rows + fixed 3-row Gauge widget height
            let dims =
                compute_modal_rect(&title, info_w, info_rows.saturating_add(3), frame.area());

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
        ModalState::ConfirmQuit { dirty_count } => {
            let title = " Unsaved Order Changes ";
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
            let dims = compute_paragraph_modal_dims(title, &lines, frame.area());
            frame.render_widget(Clear, dims.rect);
            let widget = Paragraph::new(lines).wrap(Wrap { trim: true }).block(
                Block::default()
                    .title(title)
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(theme::error_style()),
            );
            frame.render_widget(widget, dims.rect);
        }
        ModalState::Export {
            scope,
            format,
            path,
            validation_error,
        } => {
            let title = " Export Star Lists ";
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
                lines.push(Line::from(Span::styled(err.as_str(), theme::error_style())));
            }
            lines.push(Line::from(""));
            lines.push(Line::from(vec![
                Span::styled("[Enter] ", theme::success_style()),
                Span::raw("Export   "),
                Span::styled("[Esc] ", theme::key_hint()),
                Span::raw("Cancel"),
            ]));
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
        ModalState::AccountAuth {
            input,
            is_onboarding,
            validating,
            dirty_warning,
            error,
        } => {
            let title = if *is_onboarding {
                " Welcome to gh-starry — GitHub Authentication "
            } else {
                " Switch GitHub Account / Token "
            };
            let masked = "*".repeat(input.chars().count());
            let mut lines = Vec::new();
            if *is_onboarding {
                lines.push(Line::from(
                    "No GitHub token detected (GITHUB_TOKEN / GH_TOKEN / gh auth token).",
                ));
            } else if let Some(login) = &state.viewer_login {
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
                    format!(
                        "WARNING: Switching accounts discards {dirty_count} unpushed list order(s)!"
                    ),
                    theme::error_style(),
                )));
            }
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled("GitHub Token:", theme::muted())));
            lines.push(Line::from(format!("> {masked}_")));
            if *validating {
                lines.push(Line::from(Span::styled(
                    "Validating token against GitHub GraphQL...",
                    theme::loading_style(),
                )));
            } else if let Some(err) = error {
                lines.push(Line::from(Span::styled(err.as_str(), theme::error_style())));
            }
            lines.push(Line::from(""));
            let cancel_label = if *is_onboarding { "Quit" } else { "Cancel" };
            lines.push(Line::from(vec![
                Span::styled("[Enter] ", theme::success_style()),
                Span::raw("Validate & Connect   "),
                Span::styled("[Esc] ", theme::key_hint()),
                Span::raw(cancel_label),
            ]));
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
        ModalState::RepoDetail { scroll } => {
            render_repo_detail(frame, state, *scroll);
        }
        ModalState::Help { scroll } => {
            render_help_modal(frame, *scroll);
        }
    }
}

fn render_help_modal(frame: &mut Frame, scroll: u16) {
    let lines = vec![
        Line::from(Span::styled("Navigation", theme::modal_border())),
        Line::from("  j/k, Up/Down    Move selection (case-insensitive)"),
        Line::from("  PgUp / PgDn     Jump up / down one visible page"),
        Line::from("  Tab, h/l        Switch focus between Lists & Repos"),
        Line::from("  [ / ]           Shrink / widen left sidebar split"),
        Line::from("  Enter / i       Open Repo Detail modal (scrollable)"),
        Line::from("  /               Fuzzy filter (name, desc, topics, lang)"),
        Line::from("  Esc             Clear filter or multi-select"),
        Line::from(""),
        Line::from(Span::styled("Organizing Star Lists", theme::modal_border())),
        Line::from("  n / c / d       Create / Rename / Delete Star List (Lists pane)"),
        Line::from("  Space           Toggle multi-select on repos (Repos pane)"),
        Line::from("  m               Manage Lists modal (single or batch)"),
        Line::from(""),
        Line::from(Span::styled(
            "Sorting & Pushing Order",
            theme::modal_border(),
        )),
        Line::from("  s / v           Sort Picker / Reverse list order (staged)"),
        Line::from("  Alt+Up / Alt+Dn Move repo up / down (staged)"),
        Line::from("  u / p           Undo staged order / Push order to GitHub.com"),
        Line::from(""),
        Line::from(Span::styled("Account & Utilities", theme::modal_border())),
        Line::from("  a               Switch GitHub Account / Token (in-memory)"),
        Line::from("  e / o / r / ? / q   Export / Open browser / Sync / Help / Quit"),
    ];

    let base_title = " gh-starry Help (? or Esc to close) ";
    let dims = compute_paragraph_modal_dims(base_title, &lines, frame.area());
    let total_rows = lines_wrapped_height(&lines, dims.inner_width);
    let max_scroll = total_rows.saturating_sub(dims.inner_height);
    let clamped_scroll = scroll.min(max_scroll);

    let title = if dims.scrollable {
        " gh-starry Help ([j/k] Scroll, Esc to close) "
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

fn render_text_input_modal(
    frame: &mut Frame,
    title: &str,
    prompt: &str,
    value: &str,
    validation_error: Option<&str>,
) {
    let mut lines = vec![
        Line::from(Span::styled(prompt, theme::muted())),
        Line::from(format!("> {value}_")),
    ];
    if let Some(err) = validation_error {
        lines.push(Line::from(Span::styled(err, theme::error_style())));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("[Enter] ", theme::key_hint()),
        Span::raw("Confirm   "),
        Span::styled("[Esc] ", theme::key_hint()),
        Span::raw("Cancel"),
    ]));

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

fn render_repo_detail(frame: &mut Frame, state: &AppState, scroll: u16) {
    let Some(repo) = state.selected_repository() else {
        return;
    };

    let desc = repo
        .description
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or("No description.");
    let lang = repo.primary_language.as_deref().unwrap_or("Unknown");
    let topics = if repo.topics.is_empty() {
        "None".to_owned()
    } else {
        repo.topics.join(", ")
    };
    let list_names = state.list_names_for_repo(repo);
    let memberships = if list_names.is_empty() {
        "Uncategorized".to_owned()
    } else {
        list_names
            .iter()
            .map(|name| format!("[{name}]"))
            .collect::<Vec<_>>()
            .join(" ")
    };

    let lines = vec![
        Line::from(Span::styled(&repo.name_with_owner, theme::header_title())),
        Line::from(""),
        Line::from(Span::styled("Description:", theme::muted())),
        Line::from(desc),
        Line::from(""),
        Line::from(vec![
            Span::styled("Language: ", theme::muted()),
            Span::raw(lang),
            Span::styled("   Stars: ", theme::muted()),
            Span::raw(repo.stargazer_count.to_string()),
        ]),
        Line::from(vec![
            Span::styled("Lists: ", theme::muted()),
            Span::raw(memberships),
        ]),
        Line::from(vec![
            Span::styled("Topics: ", theme::muted()),
            Span::raw(topics),
        ]),
        Line::from(vec![
            Span::styled("URL: ", theme::muted()),
            Span::styled(&repo.url, theme::key_hint()),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("[j/k] ", theme::key_hint()),
            Span::raw("Scroll   "),
            Span::styled("[Esc/q/Enter/i] ", theme::key_hint()),
            Span::raw("Close"),
        ]),
    ];

    let base_title = " Repository Details ";
    let dims = compute_paragraph_modal_dims(base_title, &lines, frame.area());
    let total_rows = lines_wrapped_height(&lines, dims.inner_width);
    let max_scroll = total_rows.saturating_sub(dims.inner_height);
    let clamped_scroll = scroll.min(max_scroll);

    frame.render_widget(Clear, dims.rect);
    let widget = Paragraph::new(lines)
        .block(
            Block::default()
                .title(base_title)
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(theme::modal_border()),
        )
        .wrap(Wrap { trim: true })
        .scroll((clamped_scroll, 0));
    frame.render_widget(widget, dims.rect);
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
        state.modal = ModalState::RepoDetail { scroll: 0 };

        let backend = TestBackend::new(90, 26);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal.draw(|f| render(f, &state)).expect("draw");
        let text = buffer_text(&terminal);

        assert!(text.contains("Repository Details"));
        assert!(text.contains("ratatui/ratatui"));
        assert!(text.contains("12345"));
        assert!(text.contains("[Rust]"));
        assert!(text.contains("tui, terminal"));
        assert!(text.contains("https://github.com/ratatui/ratatui"));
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

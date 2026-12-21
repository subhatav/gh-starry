use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Borders, Clear, Gauge, List, ListItem, ListState, Paragraph, Wrap,
};

use crate::app::{AppState, ModalState, TriState};
use crate::domain::SortMode;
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
                    .border_type(BorderType::Rounded)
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
                .border_type(BorderType::Rounded)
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
        ModalState::SortPicker { selected } => {
            let area = centered_rect(44, 11, frame.area());
            frame.render_widget(Clear, area);
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Min(5), Constraint::Length(1)])
                .margin(1)
                .split(area);
            frame.render_widget(
                Block::default()
                    .title(" Sort Star List ")
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(theme::modal_border()),
                area,
            );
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
            let hints = Paragraph::new(Line::from(vec![
                Span::styled("[j/k] ", theme::key_hint()),
                Span::raw("Nav  "),
                Span::styled("[Enter] ", theme::key_hint()),
                Span::raw("Apply  "),
                Span::styled("[Esc] ", theme::key_hint()),
                Span::raw("Cancel"),
            ]));
            frame.render_widget(hints, chunks[1]);
        }
        ModalState::ConfirmPush {
            list_name,
            moves,
            total_api_calls,
            ..
        } => {
            let area = centered_rect(58, 10, frame.area());
            frame.render_widget(Clear, area);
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
                Line::from(""),
                Line::from(format!("Push new order for [{list_name}] to GitHub.com?")),
                Line::from(format!(
                    "{} repo(s) to move = {total_api_calls} API calls",
                    moves.len()
                )),
                rate_line,
                Line::from(""),
                Line::from(vec![
                    Span::styled("[Enter] ", theme::success_style()),
                    Span::raw("Confirm Push   "),
                    Span::styled("[Esc] ", theme::key_hint()),
                    Span::raw("Cancel"),
                ]),
            ];
            let widget = Paragraph::new(lines).block(
                Block::default()
                    .title(" Confirm Push Order ")
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(theme::modal_border()),
            );
            frame.render_widget(widget, area);
        }
        ModalState::PushInProgress(progress) => {
            let area = centered_rect(58, 8, frame.area());
            frame.render_widget(Clear, area);
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Length(2), Constraint::Length(3)])
                .margin(1)
                .split(area);
            frame.render_widget(
                Block::default()
                    .title(format!(" Pushing [{}] ", progress.list_name))
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(theme::loading_style()),
                area,
            );
            let info = Paragraph::new(format!(
                "Moving ({}/{}): {}",
                progress.completed, progress.total, progress.current_repo
            ));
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
            let area = centered_rect(54, 9, frame.area());
            frame.render_widget(Clear, area);
            let lines = vec![
                Line::from(""),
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
            let widget = Paragraph::new(lines).block(
                Block::default()
                    .title(" Unsaved Order Changes ")
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(theme::error_style()),
            );
            frame.render_widget(widget, area);
        }
        ModalState::Export {
            scope,
            format,
            path,
            validation_error,
        } => {
            let area = centered_rect(60, 12, frame.area());
            frame.render_widget(Clear, area);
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
            } else {
                lines.push(Line::from(""));
            }
            lines.push(Line::from(vec![
                Span::styled("[Enter] ", theme::success_style()),
                Span::raw("Export   "),
                Span::styled("[Esc] ", theme::key_hint()),
                Span::raw("Cancel"),
            ]));
            let widget = Paragraph::new(lines).block(
                Block::default()
                    .title(" Export Star Lists ")
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(theme::modal_border()),
            );
            frame.render_widget(widget, area);
        }
        ModalState::AccountAuth {
            input,
            is_onboarding,
            validating,
            dirty_warning,
            error,
        } => {
            let area = centered_rect(64, 15, frame.area());
            frame.render_widget(Clear, area);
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
            } else {
                lines.push(Line::from(""));
            }
            lines.push(Line::from(Span::styled("GitHub Token:", theme::muted())));
            lines.push(Line::from(format!("> {masked}_")));
            lines.push(Line::from(""));
            if *validating {
                lines.push(Line::from(Span::styled(
                    "Validating token against GitHub GraphQL...",
                    theme::loading_style(),
                )));
            } else if let Some(err) = error {
                lines.push(Line::from(Span::styled(err.as_str(), theme::error_style())));
            } else {
                lines.push(Line::from(""));
            }
            let cancel_label = if *is_onboarding { "Quit" } else { "Cancel" };
            lines.push(Line::from(vec![
                Span::styled("[Enter] ", theme::success_style()),
                Span::raw("Validate & Connect   "),
                Span::styled("[Esc] ", theme::key_hint()),
                Span::raw(cancel_label),
            ]));
            let widget = Paragraph::new(lines).block(
                Block::default()
                    .title(title)
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(theme::modal_border()),
            );
            frame.render_widget(widget, area);
        }
        ModalState::RepoDetail { scroll } => {
            render_repo_detail(frame, state, *scroll);
        }
        ModalState::Help => {
            let area = centered_rect(68, 24, frame.area());
            frame.render_widget(Clear, area);
            let lines = vec![
                Line::from(Span::styled("Navigation", theme::modal_border())),
                Line::from("  j/k, Up/Down    Move selection"),
                Line::from("  PgUp / PgDn     Jump up / down one visible page"),
                Line::from("  Tab, h/l        Switch focus between Lists & Repos"),
                Line::from("  [ / ]           Shrink / widen left sidebar split"),
                Line::from("  Enter / i       Open Repo Detail modal (scrollable)"),
                Line::from("  /               Fuzzy filter (name, desc, topics, lang)"),
                Line::from("  Esc             Clear filter or multi-select"),
                Line::from(""),
                Line::from(Span::styled("Organizing Star Lists", theme::modal_border())),
                Line::from("  n / R / D       Create / Rename / Delete Star List (Lists pane)"),
                Line::from("  Space           Toggle multi-select on repos (Repos pane)"),
                Line::from("  m               Manage Lists modal (single or batch)"),
                Line::from(""),
                Line::from(Span::styled(
                    "Sorting & Pushing Order",
                    theme::modal_border(),
                )),
                Line::from("  s / S           Sort Picker / Reverse list order (staged)"),
                Line::from("  J / K           Move repo down / up (staged)"),
                Line::from("  u / P           Undo staged order / Push order to GitHub.com"),
                Line::from(""),
                Line::from(Span::styled("Account & Utilities", theme::modal_border())),
                Line::from("  A               Switch GitHub Account / Token (in-memory)"),
                Line::from("  e / o / r / ? / q   Export / Open browser / Sync / Help / Quit"),
            ];
            let widget = Paragraph::new(lines).block(
                Block::default()
                    .title(" gh-starry Help (? or Esc to close) ")
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(theme::modal_border()),
            );
            frame.render_widget(widget, area);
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
            .border_type(BorderType::Rounded)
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

fn render_repo_detail(frame: &mut Frame, state: &AppState, scroll: u16) {
    let Some(repo) = state.selected_repository() else {
        return;
    };

    let area = centered_rect(76, 20, frame.area());
    frame.render_widget(Clear, area);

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

    let widget = Paragraph::new(lines)
        .block(
            Block::default()
                .title(" Repository Details ")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(theme::modal_border()),
        )
        .wrap(Wrap { trim: true })
        .scroll((scroll, 0));
    frame.render_widget(widget, area);
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::*;
    use crate::domain::{Repository, StarList};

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
        let text: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect();

        assert!(text.contains("Repository Details"));
        assert!(text.contains("ratatui/ratatui"));
        assert!(text.contains("12345"));
        assert!(text.contains("[Rust]"));
        assert!(text.contains("tui, terminal"));
        assert!(text.contains("https://github.com/ratatui/ratatui"));
    }
}

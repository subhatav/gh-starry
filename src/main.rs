use std::io::{self, Stdout};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use tokio::sync::mpsc;

use gh_starry::app::{Action, AppState, Effect, ModalState, PaneFocus, update};
use gh_starry::github::{GitHubClient, execute_reorder_push, resolve_token};
use gh_starry::ui;

struct TerminalGuard {
    terminal: Terminal<CrosstermBackend<Stdout>>,
}

impl TerminalGuard {
    fn enter() -> Result<Self> {
        enable_raw_mode().context("failed to enable terminal raw mode")?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen).context("failed to enter alternate screen")?;
        let backend = CrosstermBackend::new(stdout);
        let terminal = Terminal::new(backend).context("failed to initialize ratatui terminal")?;
        Ok(Self { terminal })
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(self.terminal.backend_mut(), LeaveAlternateScreen);
        let _ = self.terminal.show_cursor();
    }
}

fn install_panic_hook() {
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
        original_hook(panic_info);
    }));
}

fn map_key_to_action(key: KeyEvent, state: &AppState) -> Option<Action> {
    if key.kind != KeyEventKind::Press {
        return None;
    }
    if key.modifiers.contains(KeyModifiers::CONTROL) && matches!(key.code, KeyCode::Char('c' | 'C'))
    {
        return Some(Action::Quit);
    }

    let normalized_code = match key.code {
        KeyCode::Char(ch) => KeyCode::Char(ch.to_ascii_lowercase()),
        other => other,
    };

    if matches!(state.modal, ModalState::None) {
        map_normal_key(key, normalized_code, state)
    } else {
        map_modal_key(key, normalized_code, &state.modal)
    }
}

#[allow(clippy::too_many_lines)]
fn map_modal_key(key: KeyEvent, normalized_code: KeyCode, modal: &ModalState) -> Option<Action> {
    match modal {
        ModalState::AccountAuth { .. } => match key.code {
            KeyCode::Enter => Some(Action::ModalConfirm),
            KeyCode::Esc => Some(Action::ModalCancel),
            KeyCode::Backspace => Some(Action::ModalBackspace),
            KeyCode::Char(ch) => Some(Action::ModalChar(ch)),
            _ => None,
        },
        ModalState::ListForm { focused_field, .. } => match key.code {
            KeyCode::Tab | KeyCode::Down => Some(Action::ModalNextField),
            KeyCode::BackTab | KeyCode::Up => Some(Action::ModalPrevField),
            KeyCode::Char(' ') if *focused_field == gh_starry::app::ListFormField::Privacy => {
                Some(Action::ModalToggle)
            }
            KeyCode::Enter => Some(Action::ModalConfirm),
            KeyCode::Esc => Some(Action::ModalCancel),
            KeyCode::Backspace => Some(Action::ModalBackspace),
            KeyCode::Char(ch) => Some(Action::ModalChar(ch)),
            _ => None,
        },
        ModalState::ConfirmDeleteList { .. }
        | ModalState::ConfirmPush { .. }
        | ModalState::ConfirmQuit { .. } => match normalized_code {
            KeyCode::Enter | KeyCode::Char('y') => Some(Action::ModalConfirm),
            KeyCode::Esc | KeyCode::Char('n' | 'q') => Some(Action::ModalCancel),
            _ => None,
        },
        ModalState::SortPicker { .. } => match normalized_code {
            KeyCode::Char('j') | KeyCode::Down => Some(Action::ModalMoveDown),
            KeyCode::Char('k') | KeyCode::Up => Some(Action::ModalMoveUp),
            KeyCode::Enter => Some(Action::ModalConfirm),
            KeyCode::Esc | KeyCode::Char('q') => Some(Action::ModalCancel),
            _ => None,
        },
        ModalState::PushInProgress(_) | ModalState::None => None,
        ModalState::ListDetail { .. } => {
            if key.modifiers.contains(KeyModifiers::CONTROL) {
                return match normalized_code {
                    KeyCode::Char('d') => Some(Action::ModalPageDown),
                    KeyCode::Char('u') => Some(Action::ModalPageUp),
                    _ => None,
                };
            }
            match normalized_code {
                KeyCode::Char('j') | KeyCode::Down => Some(Action::ModalMoveDown),
                KeyCode::Char('k') | KeyCode::Up => Some(Action::ModalMoveUp),
                KeyCode::PageDown => Some(Action::ModalPageDown),
                KeyCode::PageUp => Some(Action::ModalPageUp),
                KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q' | 'i') => {
                    Some(Action::ModalCancel)
                }
                _ => None,
            }
        }
        ModalState::RepoDetail { .. } => {
            if key.modifiers.contains(KeyModifiers::CONTROL) {
                return match normalized_code {
                    KeyCode::Char('d') => Some(Action::ModalPageDown),
                    KeyCode::Char('u') => Some(Action::ModalPageUp),
                    _ => None,
                };
            }
            match normalized_code {
                KeyCode::Char('j') | KeyCode::Down => Some(Action::ModalMoveDown),
                KeyCode::Char('k') | KeyCode::Up => Some(Action::ModalMoveUp),
                KeyCode::PageDown => Some(Action::ModalPageDown),
                KeyCode::PageUp => Some(Action::ModalPageUp),
                KeyCode::Char(']') => Some(Action::ResizeModalWiden),
                KeyCode::Char('[') => Some(Action::ResizeModalNarrow),
                KeyCode::Char('+' | '=') => Some(Action::ResizeModalGrowHeight),
                KeyCode::Char('-') => Some(Action::ResizeModalShrinkHeight),
                KeyCode::Char('0') => Some(Action::ResizeModalReset),
                KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q' | 'i') => {
                    Some(Action::ModalCancel)
                }
                _ => None,
            }
        }
        ModalState::Help { .. } => {
            if key.modifiers.contains(KeyModifiers::CONTROL) {
                return match normalized_code {
                    KeyCode::Char('d') => Some(Action::ModalPageDown),
                    KeyCode::Char('u') => Some(Action::ModalPageUp),
                    _ => None,
                };
            }
            match normalized_code {
                KeyCode::Char('j') | KeyCode::Down => Some(Action::ModalMoveDown),
                KeyCode::Char('k') | KeyCode::Up => Some(Action::ModalMoveUp),
                KeyCode::PageDown => Some(Action::ModalPageDown),
                KeyCode::PageUp => Some(Action::ModalPageUp),
                KeyCode::Esc | KeyCode::Char('?' | 'q') => Some(Action::ModalCancel),
                _ => None,
            }
        }
        ModalState::Export { .. } => match key.code {
            KeyCode::Tab | KeyCode::Left | KeyCode::Right => Some(Action::ExportToggleScope),
            KeyCode::Up | KeyCode::Down => Some(Action::ExportToggleFormat),
            KeyCode::Enter => Some(Action::ModalConfirm),
            KeyCode::Esc => Some(Action::ModalCancel),
            KeyCode::Backspace => Some(Action::ModalBackspace),
            KeyCode::Char(ch) => Some(Action::ModalChar(ch)),
            _ => None,
        },
        ModalState::ManageLists { .. } => {
            if key.modifiers.contains(KeyModifiers::CONTROL) {
                return match normalized_code {
                    KeyCode::Char('d') => Some(Action::ModalPageDown),
                    KeyCode::Char('u') => Some(Action::ModalPageUp),
                    _ => None,
                };
            }
            match normalized_code {
                KeyCode::Char('j') | KeyCode::Down => Some(Action::ModalMoveDown),
                KeyCode::Char('k') | KeyCode::Up => Some(Action::ModalMoveUp),
                KeyCode::PageDown => Some(Action::ModalPageDown),
                KeyCode::PageUp => Some(Action::ModalPageUp),
                KeyCode::Char(' ') => Some(Action::ModalToggle),
                KeyCode::Enter => Some(Action::ModalConfirm),
                KeyCode::Esc | KeyCode::Char('q') => Some(Action::ModalCancel),
                _ => None,
            }
        }
    }
}

fn map_normal_key(key: KeyEvent, normalized_code: KeyCode, state: &AppState) -> Option<Action> {
    if state.filter_editing {
        return match key.code {
            KeyCode::Enter => Some(Action::FilterConfirm),
            KeyCode::Esc => Some(Action::ClearFilter),
            KeyCode::Backspace => Some(Action::FilterBackspace),
            KeyCode::Char(ch) => Some(Action::FilterChar(ch)),
            _ => None,
        };
    }

    if key.modifiers.contains(KeyModifiers::ALT) {
        return match key.code {
            KeyCode::Up => Some(Action::MoveRepoUp),
            KeyCode::Down => Some(Action::MoveRepoDown),
            _ => None,
        };
    }
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return match normalized_code {
            KeyCode::Char('d') => Some(Action::PageDown),
            KeyCode::Char('u') => Some(Action::PageUp),
            _ => None,
        };
    }
    match normalized_code {
        KeyCode::Char('j') | KeyCode::Down => Some(Action::MoveDown),
        KeyCode::Char('k') | KeyCode::Up => Some(Action::MoveUp),
        KeyCode::PageDown => Some(Action::PageDown),
        KeyCode::PageUp => Some(Action::PageUp),
        KeyCode::Char('h') | KeyCode::Left => Some(Action::FocusLists),
        KeyCode::Char('l') | KeyCode::Right => Some(Action::FocusRepos),
        KeyCode::Tab => Some(Action::ToggleFocus),
        KeyCode::Char('[') => Some(Action::ResizeSidebarShrink),
        KeyCode::Char(']') => Some(Action::ResizeSidebarGrow),
        KeyCode::Char('i') | KeyCode::Enter if state.focus == PaneFocus::Lists => {
            Some(Action::OpenListDetail)
        }
        KeyCode::Char('i') | KeyCode::Enter if state.focus == PaneFocus::Repos => {
            Some(Action::OpenRepoDetail)
        }
        KeyCode::Char(' ') => Some(Action::ToggleMultiSelect),
        KeyCode::Esc => {
            if state.filter_query.is_empty() {
                Some(Action::ClearMultiSelect)
            } else {
                Some(Action::ClearFilter)
            }
        }
        KeyCode::Char('/') => Some(Action::StartFilter),
        KeyCode::Char('e') => Some(Action::OpenExportModal),
        KeyCode::Char('o') => Some(Action::OpenSelectedInBrowser),
        KeyCode::Char('a') => Some(Action::OpenAccountModal),
        KeyCode::Char('?') => Some(Action::ToggleHelp),
        KeyCode::Char('n') if state.focus == PaneFocus::Lists => Some(Action::OpenCreateListModal),
        KeyCode::Char('c') if state.focus == PaneFocus::Lists => Some(Action::OpenEditListModal),
        KeyCode::Char('d') if state.focus == PaneFocus::Lists => Some(Action::OpenDeleteListModal),
        KeyCode::Char('m') => Some(Action::OpenManageListsModal),
        KeyCode::Char('s') => Some(Action::OpenSortPicker),
        KeyCode::Char('v') => Some(Action::ReverseOrder),
        KeyCode::Char('z') => Some(Action::ResetOrder),
        KeyCode::Char('p') => Some(Action::OpenPushConfirm),
        KeyCode::Char('r') => Some(Action::Refresh),
        KeyCode::Char('q') => Some(Action::Quit),
        _ => None,
    }
}

enum RuntimeMsg {
    Action(Action),
    ClientSwapped { client: GitHubClient, login: String },
}

#[allow(clippy::too_many_lines)]
fn dispatch_effects(
    effects: Vec<Effect>,
    client: Option<&GitHubClient>,
    tx: &mpsc::UnboundedSender<RuntimeMsg>,
) {
    for effect in effects {
        let tx_clone = tx.clone();
        match effect {
            Effect::ValidateAndSwitchToken { token } => {
                tokio::spawn(async move {
                    match GitHubClient::new(&token) {
                        Ok(candidate) => match candidate.fetch_viewer_login().await {
                            Ok(login) => {
                                let _ = tx_clone.send(RuntimeMsg::ClientSwapped {
                                    client: candidate,
                                    login,
                                });
                            }
                            Err(err) => {
                                let _ = tx_clone.send(RuntimeMsg::Action(
                                    Action::AccountAuthFailed(err.to_string()),
                                ));
                            }
                        },
                        Err(err) => {
                            let _ = tx_clone.send(RuntimeMsg::Action(Action::AccountAuthFailed(
                                err.to_string(),
                            )));
                        }
                    }
                });
            }
            Effect::ExportToFile { path, content } => {
                tokio::spawn(async move {
                    let result = tokio::task::spawn_blocking(move || {
                        std::fs::write(&path, content)
                            .map(|()| path)
                            .map_err(|err| err.to_string())
                    })
                    .await
                    .unwrap_or_else(|err| Err(err.to_string()));
                    let _ = tx_clone.send(RuntimeMsg::Action(Action::ExportCompleted(result)));
                });
            }
            Effect::OpenInBrowser { url } => {
                tokio::spawn(async move {
                    let result = open_url_in_browser(&url).map(|()| url);
                    let _ = tx_clone.send(RuntimeMsg::Action(Action::BrowserOpenCompleted(result)));
                });
            }
            github_effect => {
                let Some(client_clone) = client.cloned() else {
                    let _ = tx_clone.send(RuntimeMsg::Action(Action::MutationFailed(
                        "Not authenticated. Press `a` to enter a GitHub token.".to_owned(),
                    )));
                    continue;
                };
                dispatch_github_effect(github_effect, client_clone, tx_clone);
            }
        }
    }
}

#[allow(clippy::too_many_lines)]
fn dispatch_github_effect(
    effect: Effect,
    client_clone: GitHubClient,
    tx_clone: mpsc::UnboundedSender<RuntimeMsg>,
) {
    match effect {
        Effect::FetchAll => {
            tokio::spawn(async move {
                let progress_tx = tx_clone.clone();
                let action = match client_clone
                    .fetch_all_with_progress(|progress| {
                        let _ =
                            progress_tx.send(RuntimeMsg::Action(Action::SyncProgress(progress)));
                    })
                    .await
                {
                    Ok(snapshot) => Action::SyncSucceeded(snapshot),
                    Err(err) => Action::SyncFailed(err.to_string()),
                };
                let _ = tx_clone.send(RuntimeMsg::Action(action));
            });
        }
        Effect::CreateList {
            name,
            description,
            is_private,
        } => {
            tokio::spawn(async move {
                let action = match client_clone
                    .create_user_list(&name, description.as_deref(), is_private)
                    .await
                {
                    Ok(list) => Action::ListCreated(list),
                    Err(err) => Action::MutationFailed(err.to_string()),
                };
                let _ = tx_clone.send(RuntimeMsg::Action(action));
            });
        }
        Effect::UpdateList {
            list_id,
            name,
            description,
            is_private,
        } => {
            tokio::spawn(async move {
                let action = match client_clone
                    .update_user_list(&list_id, &name, description.as_deref(), is_private)
                    .await
                {
                    Ok(list) => Action::ListUpdated(list),
                    Err(err) => Action::MutationFailed(err.to_string()),
                };
                let _ = tx_clone.send(RuntimeMsg::Action(action));
            });
        }
        Effect::DeleteList { list_id } => {
            tokio::spawn(async move {
                let action = match client_clone.delete_user_list(&list_id).await {
                    Ok(()) => Action::ListDeleted(list_id),
                    Err(err) => Action::MutationFailed(err.to_string()),
                };
                let _ = tx_clone.send(RuntimeMsg::Action(action));
            });
        }
        Effect::UpdateRepoMemberships { updates } => {
            tokio::spawn(async move {
                let mut succeeded = Vec::new();
                let mut failure = None;
                for (repo_id, list_ids) in updates {
                    match client_clone
                        .update_user_lists_for_item(&repo_id, &list_ids)
                        .await
                    {
                        Ok(confirmed) => succeeded.push((repo_id, confirmed)),
                        Err(err) => {
                            failure = Some(err.to_string());
                            break;
                        }
                    }
                }
                let _ = tx_clone.send(RuntimeMsg::Action(Action::BatchMembershipsCompleted {
                    updated: succeeded,
                    error: failure,
                }));
            });
        }
        Effect::PushListOrder {
            list_id,
            list_name,
            moves,
            delay_ms,
        } => {
            tokio::spawn(async move {
                let (action_tx, mut action_rx) = mpsc::unbounded_channel::<Action>();
                let forward_tx = tx_clone.clone();
                let forwarder = tokio::spawn(async move {
                    while let Some(action) = action_rx.recv().await {
                        let _ = forward_tx.send(RuntimeMsg::Action(action));
                    }
                });
                execute_reorder_push(client_clone, list_id, list_name, moves, delay_ms, action_tx)
                    .await;
                let _ = forwarder.await;
            });
        }
        Effect::ValidateAndSwitchToken { .. }
        | Effect::ExportToFile { .. }
        | Effect::OpenInBrowser { .. } => {}
    }
}

fn open_url_in_browser(url: &str) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    let launcher = "open";
    #[cfg(not(target_os = "macos"))]
    let launcher = "xdg-open";

    Command::new(launcher)
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|err| err.to_string())
}

#[tokio::main]
async fn main() -> Result<()> {
    let mut client = resolve_token()
        .ok()
        .and_then(|token| GitHubClient::new(&token).ok());

    install_panic_hook();
    let mut guard = TerminalGuard::enter()?;

    let mut state = AppState::new();
    if let Ok(size) = guard.terminal.size() {
        let (lists_page_size, repos_page_size) = ui::compute_pane_page_sizes(size.height);
        let _ = update(
            &mut state,
            Action::ViewportResized {
                terminal_width: size.width,
                terminal_height: size.height,
                lists_page_size,
                repos_page_size,
            },
        );
    }

    let (tx, mut rx) = mpsc::unbounded_channel::<RuntimeMsg>();

    if client.is_some() {
        let initial_effects = update(&mut state, Action::Refresh);
        dispatch_effects(initial_effects, client.as_ref(), &tx);
    } else {
        state.modal = ModalState::AccountAuth {
            input: String::new(),
            is_onboarding: true,
            validating: false,
            dirty_warning: None,
            error: None,
        };
    }

    let mut last_tick = Instant::now();
    let tick_rate = Duration::from_millis(100);

    while !state.should_quit {
        guard
            .terminal
            .draw(|frame| ui::render(frame, &state))
            .context("failed to draw TUI frame")?;

        while let Ok(msg) = rx.try_recv() {
            let action = match msg {
                RuntimeMsg::Action(action) => action,
                RuntimeMsg::ClientSwapped {
                    client: new_client,
                    login,
                } => {
                    client = Some(new_client);
                    Action::AccountAuthSucceeded { login }
                }
            };
            let effects = update(&mut state, action);
            dispatch_effects(effects, client.as_ref(), &tx);
        }

        if last_tick.elapsed() >= tick_rate {
            let effects = update(&mut state, Action::Tick);
            dispatch_effects(effects, client.as_ref(), &tx);
            last_tick = Instant::now();
        }

        if event::poll(Duration::from_millis(50)).context("failed to poll terminal events")? {
            match event::read().context("failed to read terminal event")? {
                Event::Key(key) => {
                    if let Some(action) = map_key_to_action(key, &state) {
                        let effects = update(&mut state, action);
                        dispatch_effects(effects, client.as_ref(), &tx);
                    }
                }
                Event::Resize(cols, rows) => {
                    let (lists_page_size, repos_page_size) = ui::compute_pane_page_sizes(rows);
                    let effects = update(
                        &mut state,
                        Action::ViewportResized {
                            terminal_width: cols,
                            terminal_height: rows,
                            lists_page_size,
                            repos_page_size,
                        },
                    );
                    dispatch_effects(effects, client.as_ref(), &tx);
                }
                _ => {}
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    use super::*;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn alt_key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::ALT)
    }

    #[test]
    fn alt_up_and_alt_down_reorder_repos() {
        let mut state = AppState::new();
        state.focus = PaneFocus::Repos;
        assert_eq!(
            map_key_to_action(alt_key(KeyCode::Up), &state),
            Some(Action::MoveRepoUp)
        );
        assert_eq!(
            map_key_to_action(alt_key(KeyCode::Down), &state),
            Some(Action::MoveRepoDown)
        );
    }

    #[test]
    fn normal_mode_shortcuts_are_case_insensitive_with_resolved_collisions() {
        let mut state = AppState::new();
        state.focus = PaneFocus::Lists;

        let pairs: &[(char, char, Action)] = &[
            ('j', 'J', Action::MoveDown),
            ('k', 'K', Action::MoveUp),
            ('h', 'H', Action::FocusLists),
            ('l', 'L', Action::FocusRepos),
            ('n', 'N', Action::OpenCreateListModal),
            ('c', 'C', Action::OpenEditListModal),
            ('d', 'D', Action::OpenDeleteListModal),
            ('r', 'R', Action::Refresh),
            ('s', 'S', Action::OpenSortPicker),
            ('v', 'V', Action::ReverseOrder),
            ('p', 'P', Action::OpenPushConfirm),
            ('z', 'Z', Action::ResetOrder),
            ('a', 'A', Action::OpenAccountModal),
            ('m', 'M', Action::OpenManageListsModal),
            ('e', 'E', Action::OpenExportModal),
            ('o', 'O', Action::OpenSelectedInBrowser),
            ('i', 'I', Action::OpenListDetail),
            ('q', 'Q', Action::Quit),
        ];

        for (lower, upper, expected) in pairs {
            assert_eq!(
                map_key_to_action(key(KeyCode::Char(*lower)), &state),
                Some(expected.clone()),
                "lowercase '{lower}'"
            );
            assert_eq!(
                map_key_to_action(key(KeyCode::Char(*upper)), &state),
                Some(expected.clone()),
                "uppercase '{upper}'"
            );
        }
    }

    #[test]
    fn text_input_and_filter_preserve_exact_case() {
        let mut state = AppState::new();
        state.filter_editing = true;
        assert_eq!(
            map_key_to_action(key(KeyCode::Char('A')), &state),
            Some(Action::FilterChar('A'))
        );
        assert_eq!(
            map_key_to_action(key(KeyCode::Char('a')), &state),
            Some(Action::FilterChar('a'))
        );

        state.filter_editing = false;
        state.modal = ModalState::ListForm {
            mode: gh_starry::app::ListFormMode::Create,
            name: String::new(),
            description: String::new(),
            is_private: false,
            focused_field: gh_starry::app::ListFormField::Name,
            validation_error: None,
        };
        assert_eq!(
            map_key_to_action(key(KeyCode::Char('R')), &state),
            Some(Action::ModalChar('R'))
        );
        assert_eq!(
            map_key_to_action(key(KeyCode::Char('r')), &state),
            Some(Action::ModalChar('r'))
        );
    }

    #[test]
    fn non_text_modals_are_case_insensitive_and_support_paging() {
        let mut state = AppState::new();
        state.modal = ModalState::Help { scroll: 0 };
        assert_eq!(
            map_key_to_action(key(KeyCode::Char('J')), &state),
            Some(Action::ModalMoveDown)
        );
        assert_eq!(
            map_key_to_action(key(KeyCode::Char('K')), &state),
            Some(Action::ModalMoveUp)
        );
        assert_eq!(
            map_key_to_action(key(KeyCode::PageDown), &state),
            Some(Action::ModalPageDown)
        );
        assert_eq!(
            map_key_to_action(
                KeyEvent::new(KeyCode::Char('d'), KeyModifiers::CONTROL),
                &state
            ),
            Some(Action::ModalPageDown)
        );
        assert_eq!(
            map_key_to_action(
                KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL),
                &state
            ),
            Some(Action::ModalPageUp)
        );
        assert_eq!(
            map_key_to_action(key(KeyCode::PageUp), &state),
            Some(Action::ModalPageUp)
        );

        // Main view Ctrl+d / Ctrl+u universal pagination
        let normal = AppState::new();
        assert_eq!(
            map_key_to_action(
                KeyEvent::new(KeyCode::Char('d'), KeyModifiers::CONTROL),
                &normal
            ),
            Some(Action::PageDown)
        );
        assert_eq!(
            map_key_to_action(
                KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL),
                &normal
            ),
            Some(Action::PageUp)
        );
        assert_eq!(
            map_key_to_action(key(KeyCode::Char('Q')), &state),
            Some(Action::ModalCancel)
        );
    }
}

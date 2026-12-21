use std::io::{self, Stdout};
use std::process::{Command, Stdio};
use std::time::Duration;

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
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        return Some(Action::Quit);
    }

    match &state.modal {
        ModalState::CreateList { .. } | ModalState::RenameList { .. } => match key.code {
            KeyCode::Enter => Some(Action::ModalConfirm),
            KeyCode::Esc => Some(Action::ModalCancel),
            KeyCode::Backspace => Some(Action::ModalBackspace),
            KeyCode::Char(ch) => Some(Action::ModalChar(ch)),
            _ => None,
        },
        ModalState::ConfirmDeleteList { .. }
        | ModalState::ConfirmPush { .. }
        | ModalState::ConfirmQuit { .. } => match key.code {
            KeyCode::Enter | KeyCode::Char('y' | 'Y') => Some(Action::ModalConfirm),
            KeyCode::Esc | KeyCode::Char('n' | 'N' | 'q') => Some(Action::ModalCancel),
            _ => None,
        },
        ModalState::SortPicker { .. } => match key.code {
            KeyCode::Char('j') | KeyCode::Down => Some(Action::ModalMoveDown),
            KeyCode::Char('k') | KeyCode::Up => Some(Action::ModalMoveUp),
            KeyCode::Enter => Some(Action::ModalConfirm),
            KeyCode::Esc | KeyCode::Char('q') => Some(Action::ModalCancel),
            _ => None,
        },
        ModalState::PushInProgress(_) => None,
        ModalState::Help => match key.code {
            KeyCode::Esc | KeyCode::Char('?' | 'q') => Some(Action::ModalCancel),
            _ => None,
        },
        ModalState::Export { .. } => match key.code {
            KeyCode::Tab | KeyCode::Left | KeyCode::Right => Some(Action::ExportToggleScope),
            KeyCode::Up | KeyCode::Down => Some(Action::ExportToggleFormat),
            KeyCode::Enter => Some(Action::ModalConfirm),
            KeyCode::Esc => Some(Action::ModalCancel),
            KeyCode::Backspace => Some(Action::ModalBackspace),
            KeyCode::Char(ch) => Some(Action::ModalChar(ch)),
            _ => None,
        },
        ModalState::ManageLists { .. } => match key.code {
            KeyCode::Char('j') | KeyCode::Down => Some(Action::ModalMoveDown),
            KeyCode::Char('k') | KeyCode::Up => Some(Action::ModalMoveUp),
            KeyCode::Char(' ') => Some(Action::ModalToggle),
            KeyCode::Enter => Some(Action::ModalConfirm),
            KeyCode::Esc | KeyCode::Char('q') => Some(Action::ModalCancel),
            _ => None,
        },
        ModalState::None if state.filter_editing => match key.code {
            KeyCode::Enter => Some(Action::FilterConfirm),
            KeyCode::Esc => Some(Action::ClearFilter),
            KeyCode::Backspace => Some(Action::FilterBackspace),
            KeyCode::Char(ch) => Some(Action::FilterChar(ch)),
            _ => None,
        },
        ModalState::None => match key.code {
            KeyCode::Char('j') | KeyCode::Down => Some(Action::MoveDown),
            KeyCode::Char('k') | KeyCode::Up => Some(Action::MoveUp),
            KeyCode::Char('h') | KeyCode::Left => Some(Action::FocusLists),
            KeyCode::Char('l') | KeyCode::Right => Some(Action::FocusRepos),
            KeyCode::Tab => Some(Action::ToggleFocus),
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
            KeyCode::Char('?') => Some(Action::ToggleHelp),
            KeyCode::Char('n') if state.focus == PaneFocus::Lists => {
                Some(Action::OpenCreateListModal)
            }
            KeyCode::Char('R') if state.focus == PaneFocus::Lists => {
                Some(Action::OpenRenameListModal)
            }
            KeyCode::Char('D') if state.focus == PaneFocus::Lists => {
                Some(Action::OpenDeleteListModal)
            }
            KeyCode::Char('m') => Some(Action::OpenManageListsModal),
            KeyCode::Char('s') => Some(Action::OpenSortPicker),
            KeyCode::Char('S') => Some(Action::ReverseOrder),
            KeyCode::Char('J') => Some(Action::MoveRepoDown),
            KeyCode::Char('K') => Some(Action::MoveRepoUp),
            KeyCode::Char('u') => Some(Action::UndoOrder),
            KeyCode::Char('P') => Some(Action::OpenPushConfirm),
            KeyCode::Char('r') => Some(Action::Refresh),
            KeyCode::Char('q') => Some(Action::Quit),
            _ => None,
        },
    }
}

fn dispatch_effects(
    effects: Vec<Effect>,
    client: &GitHubClient,
    tx: &mpsc::UnboundedSender<Action>,
) {
    for effect in effects {
        let client_clone = client.clone();
        let tx_clone = tx.clone();
        match effect {
            Effect::FetchAll => {
                tokio::spawn(async move {
                    let action = match client_clone.fetch_all().await {
                        Ok(snapshot) => Action::SyncSucceeded(snapshot),
                        Err(err) => Action::SyncFailed(err.to_string()),
                    };
                    let _ = tx_clone.send(action);
                });
            }
            Effect::CreateList { name } => {
                tokio::spawn(async move {
                    let action = match client_clone.create_user_list(&name).await {
                        Ok(list) => Action::ListCreated(list),
                        Err(err) => Action::MutationFailed(err.to_string()),
                    };
                    let _ = tx_clone.send(action);
                });
            }
            Effect::RenameList { list_id, name } => {
                tokio::spawn(async move {
                    let action = match client_clone.update_user_list(&list_id, &name).await {
                        Ok(list) => Action::ListRenamed(list),
                        Err(err) => Action::MutationFailed(err.to_string()),
                    };
                    let _ = tx_clone.send(action);
                });
            }
            Effect::DeleteList { list_id } => {
                tokio::spawn(async move {
                    let action = match client_clone.delete_user_list(&list_id).await {
                        Ok(()) => Action::ListDeleted(list_id),
                        Err(err) => Action::MutationFailed(err.to_string()),
                    };
                    let _ = tx_clone.send(action);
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
                    let _ = tx_clone.send(Action::BatchMembershipsCompleted {
                        updated: succeeded,
                        error: failure,
                    });
                });
            }
            Effect::PushListOrder {
                list_id,
                list_name,
                moves,
                delay_ms,
            } => {
                tokio::spawn(async move {
                    execute_reorder_push(
                        client_clone,
                        list_id,
                        list_name,
                        moves,
                        delay_ms,
                        tx_clone,
                    )
                    .await;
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
                    let _ = tx_clone.send(Action::ExportCompleted(result));
                });
            }
            Effect::OpenInBrowser { url } => {
                tokio::spawn(async move {
                    let result = open_url_in_browser(&url).map(|()| url);
                    let _ = tx_clone.send(Action::BrowserOpenCompleted(result));
                });
            }
        }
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
    let token = resolve_token().context("GitHub authentication failed")?;
    let client = GitHubClient::new(&token).context("failed to initialize GitHub GraphQL client")?;

    install_panic_hook();
    let mut guard = TerminalGuard::enter()?;

    let mut state = AppState::new();
    let (tx, mut rx) = mpsc::unbounded_channel::<Action>();

    // Trigger initial non-blocking sync on startup.
    let initial_effects = update(&mut state, Action::Refresh);
    dispatch_effects(initial_effects, &client, &tx);

    while !state.should_quit {
        guard
            .terminal
            .draw(|frame| ui::render(frame, &state))
            .context("failed to draw TUI frame")?;

        while let Ok(action) = rx.try_recv() {
            let effects = update(&mut state, action);
            dispatch_effects(effects, &client, &tx);
        }

        if event::poll(Duration::from_millis(50)).context("failed to poll terminal events")?
            && let Event::Key(key) = event::read().context("failed to read terminal event")?
            && let Some(action) = map_key_to_action(key, &state)
        {
            let effects = update(&mut state, action);
            dispatch_effects(effects, &client, &tx);
        }
    }

    Ok(())
}

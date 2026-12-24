mod input;

use std::io::{self, Stdout};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, Event};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use tokio::sync::mpsc;

use gh_starry::app::{Action, AppState, Effect, ModalState, update};
use gh_starry::cli::{
    CliCommand, format_help, format_update_help, format_version, parse_args, update as cli_update,
};
use gh_starry::github::{GitHubClient, execute_reorder_push, resolve_token};
use gh_starry::ui;

struct TerminalGuard {
    terminal: Terminal<CrosstermBackend<Stdout>>,
}

impl TerminalGuard {
    fn enter() -> Result<Self> {
        enable_raw_mode().context("failed to enable terminal raw mode")?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen, EnableMouseCapture)
            .context("failed to enter alternate screen and enable mouse capture")?;
        let backend = CrosstermBackend::new(stdout);
        let terminal = Terminal::new(backend).context("failed to initialize ratatui terminal")?;
        Ok(Self { terminal })
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(
            self.terminal.backend_mut(),
            DisableMouseCapture,
            LeaveAlternateScreen
        );
        let _ = self.terminal.show_cursor();
    }
}

fn install_panic_hook() {
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), DisableMouseCapture, LeaveAlternateScreen);
        original_hook(panic_info);
    }));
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
#[allow(clippy::too_many_lines)]
async fn main() -> Result<()> {
    match parse_args(std::env::args().skip(1)) {
        Ok(CliCommand::RunTui) => {}
        Ok(CliCommand::Help) => {
            println!("{}", format_help());
            return Ok(());
        }
        Ok(CliCommand::UpdateHelp) => {
            println!("{}", format_update_help());
            return Ok(());
        }
        Ok(CliCommand::Version) => {
            println!("{}", format_version());
            return Ok(());
        }
        Ok(CliCommand::Update) => match cli_update::run_update_check().await {
            Ok(message) => {
                println!("{message}");
                return Ok(());
            }
            Err(err) => {
                eprintln!("error: {err}");
                std::process::exit(1);
            }
        },
        Err(err) => {
            eprintln!("error: {err}\nRun 'gh-starry --help' for usage.");
            std::process::exit(2);
        }
    }

    let mut client = resolve_token()
        .ok()
        .and_then(|token| GitHubClient::new(&token).ok());

    install_panic_hook();
    let mut guard = TerminalGuard::enter()?;

    let mut state = AppState::new();
    if let Ok(size) = guard.terminal.size() {
        let (lists_page_size, repos_page_size) =
            ui::compute_pane_page_sizes(size.height, state.detail_pane_height);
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

    while !state.should_quit {
        let tick_rate = if state.is_animation_active() {
            Duration::from_millis(80)
        } else {
            Duration::from_millis(200)
        };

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

        let poll_timeout = tick_rate
            .saturating_sub(last_tick.elapsed())
            .min(Duration::from_millis(50));
        if event::poll(poll_timeout).context("failed to poll terminal events")? {
            match event::read().context("failed to read terminal event")? {
                Event::Key(key) => {
                    if let Some(action) = input::map_key_to_action(key, &state) {
                        let effects = update(&mut state, action);
                        dispatch_effects(effects, client.as_ref(), &tx);
                    }
                }
                Event::Mouse(mouse) => {
                    let area = ratatui::layout::Rect::new(
                        0,
                        0,
                        state.terminal_width,
                        state.terminal_height,
                    );
                    if let Some(action) = input::map_mouse_to_action(mouse, area, &state) {
                        let effects = update(&mut state, action);
                        dispatch_effects(effects, client.as_ref(), &tx);
                    }
                }
                Event::Resize(cols, rows) => {
                    let (lists_page_size, repos_page_size) =
                        ui::compute_pane_page_sizes(rows, state.detail_pane_height);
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

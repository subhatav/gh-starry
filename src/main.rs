use std::io::{self, Stdout};
use std::time::Duration;

use anyhow::{Context, Result};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use tokio::sync::mpsc;

use gh_starry::app::{update, Action, AppState, Effect};
use gh_starry::github::{resolve_token, GitHubClient};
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

fn map_key_to_action(key: KeyEvent) -> Option<Action> {
    if key.kind != KeyEventKind::Press {
        return None;
    }
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        return Some(Action::Quit);
    }
    match key.code {
        KeyCode::Char('j') | KeyCode::Down => Some(Action::MoveDown),
        KeyCode::Char('k') | KeyCode::Up => Some(Action::MoveUp),
        KeyCode::Char('h') | KeyCode::Left => Some(Action::FocusLists),
        KeyCode::Char('l') | KeyCode::Right => Some(Action::FocusRepos),
        KeyCode::Tab => Some(Action::ToggleFocus),
        KeyCode::Char('r') => Some(Action::Refresh),
        KeyCode::Char('q') => Some(Action::Quit),
        _ => None,
    }
}

fn dispatch_effects(
    effects: Vec<Effect>,
    client: &GitHubClient,
    tx: &mpsc::UnboundedSender<Action>,
) {
    for effect in effects {
        match effect {
            Effect::FetchAll => {
                let client_clone = client.clone();
                let tx_clone = tx.clone();
                tokio::spawn(async move {
                    let action = match client_clone.fetch_all().await {
                        Ok(snapshot) => Action::SyncSucceeded(snapshot),
                        Err(err) => Action::SyncFailed(err.to_string()),
                    };
                    let _ = tx_clone.send(action);
                });
            }
        }
    }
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

        if event::poll(Duration::from_millis(50)).context("failed to poll terminal events")? {
            if let Event::Key(key) = event::read().context("failed to read terminal event")? {
                if let Some(action) = map_key_to_action(key) {
                    let effects = update(&mut state, action);
                    dispatch_effects(effects, &client, &tx);
                }
            }
        }
    }

    Ok(())
}

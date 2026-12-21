use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::app::{AppState, SyncStatus, ToastKind};
use crate::ui::theme;

/// Renders the bottom detail bar (selected repo description, list memberships, rate limit)
/// and keybinding/status/toast footer.
#[allow(clippy::too_many_lines)]
pub fn render(frame: &mut Frame, area: Rect, state: &AppState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(4), Constraint::Length(1)])
        .split(area);

    let (desc_line, lists_line) = if let Some(repo) = state.selected_repository() {
        let desc = repo
            .description
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or("No description.");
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
        let topics_suffix = if repo.topics.is_empty() {
            String::new()
        } else {
            format!("  |  Topics: {}", repo.topics.join(", "))
        };
        (
            Line::from(format!("{} — {desc}", repo.name_with_owner)),
            Line::from(vec![
                Span::styled("Lists: ", theme::muted()),
                Span::raw(memberships),
                Span::styled(topics_suffix, theme::muted()),
            ]),
        )
    } else {
        (
            Line::from(Span::styled("No repository selected.", theme::muted())),
            Line::from(""),
        )
    };

    let detail = Paragraph::new(vec![desc_line, lists_line]).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(theme::border_unfocused()),
    );
    frame.render_widget(detail, chunks[0]);

    let rate_limit_span = match &state.rate_limit {
        Some(rl) if rl.remaining == 0 => Span::styled(
            format!(
                "Rate Limit EXHAUSTED (0/{}, resets {})",
                rl.limit, rl.reset_at
            ),
            theme::error_style(),
        ),
        Some(rl) => Span::styled(
            format!("Rate Limit: {}/{}", rl.remaining, rl.limit),
            theme::muted(),
        ),
        None => Span::styled("Rate Limit: --", theme::muted()),
    };

    let status_span = if state.mutation_in_flight {
        Span::styled(" [Saving...]", theme::loading_style())
    } else if let Some(toast) = &state.toast {
        let style = match toast.kind {
            ToastKind::Info => theme::loading_style(),
            ToastKind::Success => theme::success_style(),
            ToastKind::Error => theme::error_style(),
        };
        Span::styled(format!(" [{}]", toast.message), style)
    } else {
        match &state.sync_status {
            SyncStatus::Idle => Span::raw(""),
            SyncStatus::Loading => Span::styled(" [Syncing...]", theme::loading_style()),
            SyncStatus::Error(msg) => {
                Span::styled(format!(" [Error: {msg}]"), theme::error_style())
            }
        }
    };

    let user_span = match &state.viewer_login {
        Some(login) => Span::styled(format!("@{login} | "), theme::key_hint()),
        None => Span::raw(""),
    };

    let footer = Paragraph::new(Line::from(vec![
        user_span,
        Span::styled("[j/k] ", theme::key_hint()),
        Span::raw("Nav "),
        Span::styled("[Tab] ", theme::key_hint()),
        Span::raw("Pane "),
        Span::styled("[Space] ", theme::key_hint()),
        Span::raw("Sel "),
        Span::styled("[m] ", theme::key_hint()),
        Span::raw("Lists "),
        Span::styled("[s/S] ", theme::key_hint()),
        Span::raw("Sort "),
        Span::styled("[J/K] ", theme::key_hint()),
        Span::raw("Move "),
        Span::styled("[P] ", theme::key_hint()),
        Span::raw("Push "),
        Span::styled("[u] ", theme::key_hint()),
        Span::raw("Undo "),
        Span::styled("[/] ", theme::key_hint()),
        Span::raw("Filter "),
        Span::styled("[e] ", theme::key_hint()),
        Span::raw("Export "),
        Span::styled("[o] ", theme::key_hint()),
        Span::raw("Open "),
        Span::styled("[?] ", theme::key_hint()),
        Span::raw("Help | "),
        rate_limit_span,
        status_span,
    ]));
    frame.render_widget(footer, chunks[1]);
}

pub mod detail_pane;
pub mod lists_pane;
pub mod modal;
pub mod repos_pane;
pub mod theme;

use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout};

use crate::app::AppState;

/// Renders the root 2-pane TUI layout (Lists sidebar + Repos table + Detail/Status bar)
/// and any active modal overlay.
pub fn render(frame: &mut Frame, state: &AppState) {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(5), Constraint::Length(5)])
        .split(frame.area());

    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(28), Constraint::Min(30)])
        .split(vertical[0]);

    lists_pane::render(frame, horizontal[0], state);
    repos_pane::render(frame, horizontal[1], state);
    detail_pane::render(frame, vertical[1], state);
    modal::render(frame, state);
}

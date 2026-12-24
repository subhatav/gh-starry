pub mod detail_pane;
pub mod header;
pub mod hit_map;
pub mod lists_pane;
pub mod modal;
pub mod repos_pane;
pub mod theme;

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use crate::app::AppState;
use crate::ui::theme::ThemePalette;

/// Minimum usable terminal width in columns.
pub const MIN_TERMINAL_WIDTH: u16 = 60;
/// Minimum usable terminal height in rows.
pub const MIN_TERMINAL_HEIGHT: u16 = 16;
/// Minimum sidebar column width when rendering the normal layout.
pub const MIN_SIDEBAR_COLS: u16 = 34;
/// Maximum sidebar column width when rendering the normal layout.
pub const MAX_SIDEBAR_COLS: u16 = 52;
/// Minimum column width reserved for the right repository pane.
pub const MIN_REPOS_COLS: u16 = 30;
/// Minimum vertical rows reserved for the 2-pane workspace above the bottom detail pane.
pub const MIN_WORKSPACE_HEIGHT: u16 = 6;

/// Computes the effective bottom Repo Details Pane height in rows (excluding the 1-row ribbon),
/// clamped between `MIN_DETAIL_PANE_HEIGHT` and the safe maximum for `terminal_height`.
#[must_use]
pub fn compute_detail_pane_height(terminal_height: u16, requested: u16) -> u16 {
    let min_h = crate::app::state::MIN_DETAIL_PANE_HEIGHT;
    let max_from_workspace = terminal_height.saturating_sub(MIN_WORKSPACE_HEIGHT + 2);
    let max_from_pct = terminal_height / 3;
    let max_allowed = max_from_workspace.min(max_from_pct).max(min_h);
    requested.clamp(min_h, max_allowed)
}

/// Computes the left sidebar width in columns from the total terminal width and
/// percentage split, clamped to sensible min/max bounds so neither pane collapses.
#[must_use]
pub fn compute_sidebar_width(total_width: u16, pct: u16) -> u16 {
    let raw = (u32::from(total_width) * u32::from(pct)) / 100;
    let max_allowed = total_width
        .saturating_sub(MIN_REPOS_COLS)
        .min(MAX_SIDEBAR_COLS);
    let min_allowed = MIN_SIDEBAR_COLS.min(max_allowed);
    let clamped = raw.clamp(u32::from(min_allowed), u32::from(max_allowed));
    u16::try_from(clamped).unwrap_or(min_allowed)
}

/// Computes the exact `(min_pct, max_pct)` percentage bounds within
/// `[MIN_SIDEBAR_PCT, MAX_SIDEBAR_PCT]` that correspond to the effective visual
/// sidebar width bounds for `total_width`. Clamping `sidebar_width_pct` to this
/// range prevents dead overshoot so reversing resize direction responds on the
/// very first keypress.
#[must_use]
pub fn effective_sidebar_pct_bounds(total_width: u16) -> (u16, u16) {
    let min_w = compute_sidebar_width(total_width, crate::app::state::MIN_SIDEBAR_PCT);
    let max_w = compute_sidebar_width(total_width, crate::app::state::MAX_SIDEBAR_PCT);

    let mut effective_min = crate::app::state::MIN_SIDEBAR_PCT;
    for pct in crate::app::state::MIN_SIDEBAR_PCT..=crate::app::state::MAX_SIDEBAR_PCT {
        if compute_sidebar_width(total_width, pct) == min_w {
            effective_min = pct;
        } else {
            break;
        }
    }

    let mut effective_max = crate::app::state::MAX_SIDEBAR_PCT;
    for pct in (crate::app::state::MIN_SIDEBAR_PCT..=crate::app::state::MAX_SIDEBAR_PCT).rev() {
        if compute_sidebar_width(total_width, pct) == max_w {
            effective_max = pct;
        } else {
            break;
        }
    }

    if effective_min > effective_max {
        (effective_max, effective_max)
    } else {
        (effective_min, effective_max)
    }
}

/// Computes `(lists_page_size, repos_page_size)` from the terminal height and
/// bottom detail pane height using the exact root layout geometry (1 header row +
/// `detail_pane_height` + 1 ribbon row + 4 Views rows + pane borders and table
/// header), clamped to at least 1 row each.
#[must_use]
pub fn compute_pane_page_sizes(terminal_height: u16, detail_pane_height: u16) -> (usize, usize) {
    let effective_detail = compute_detail_pane_height(terminal_height, detail_pane_height);
    let workspace_height = terminal_height.saturating_sub(effective_detail.saturating_add(2));
    let lists_inner = workspace_height.saturating_sub(4).saturating_sub(2);
    let repos_inner = workspace_height.saturating_sub(2).saturating_sub(1);
    (
        usize::from(lists_inner).max(1),
        usize::from(repos_inner).max(1),
    )
}

/// Renders the root TUI layout:
/// - `< 60x16` guard: centered "Terminal too small" message
/// - Top Header Bar (1 row)
/// - 2-pane workspace (split left sidebar + right repository table)
/// - Bottom wrapped detail pane + keybinding footer (6 rows)
/// - Active modal overlay
pub fn render(frame: &mut Frame, state: &AppState) {
    let area = frame.area();
    let palette = theme::palette(state.theme);
    frame.render_widget(Block::default().style(palette.surface_style()), area);

    if area.width < MIN_TERMINAL_WIDTH || area.height < MIN_TERMINAL_HEIGHT {
        render_too_small(frame, area, &palette);
        return;
    }

    let detail_h = compute_detail_pane_height(area.height, state.detail_pane_height);
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(MIN_WORKSPACE_HEIGHT),
            Constraint::Length(detail_h.saturating_add(1)),
        ])
        .split(area);

    let sidebar_w = compute_sidebar_width(vertical[1].width, state.sidebar_width_pct);
    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(sidebar_w),
            Constraint::Min(MIN_REPOS_COLS),
        ])
        .split(vertical[1]);

    let visible_repos = state.visible_repos();
    let selected_repo = visible_repos.get(state.selected_repo).copied();

    header::render(frame, vertical[0], state, &palette);
    lists_pane::render(frame, horizontal[0], state, &palette);
    repos_pane::render(frame, horizontal[1], state, &visible_repos, &palette);
    detail_pane::render(frame, vertical[2], state, selected_repo, &palette);
    modal::render(frame, state, &palette);
    if state.modal == crate::app::ModalState::None && state.is_first_load_syncing() {
        modal::render_sync_overlay(frame, state, &palette);
    }
}

fn render_too_small(frame: &mut Frame, area: Rect, palette: &ThemePalette) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let lines = vec![
        Line::from(Span::styled("Terminal too small", palette.error_style())),
        Line::from(format!(
            "Current: {}x{}  |  Minimum: {}x{}",
            area.width, area.height, MIN_TERMINAL_WIDTH, MIN_TERMINAL_HEIGHT
        )),
        Line::from(Span::styled(
            "Resize window or press q to quit",
            palette.muted(),
        )),
    ];

    let msg_height = u16::try_from(lines.len()).unwrap_or(3).min(area.height);
    let top_pad = area.height.saturating_sub(msg_height) / 2;
    let centered = Rect::new(
        area.x,
        area.y.saturating_add(top_pad),
        area.width,
        msg_height,
    );
    frame.render_widget(
        Paragraph::new(lines)
            .style(palette.surface_style())
            .alignment(Alignment::Center),
        centered,
    );
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::*;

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
    fn compute_sidebar_width_clamps_to_bounds() {
        assert_eq!(compute_sidebar_width(120, 30), 36);
        assert_eq!(compute_sidebar_width(60, 30), 30);
        assert_eq!(compute_sidebar_width(240, 30), MAX_SIDEBAR_COLS);
        assert_eq!(compute_sidebar_width(120, 20), MIN_SIDEBAR_COLS);
        assert_eq!(compute_sidebar_width(160, 20), MIN_SIDEBAR_COLS);
        assert_eq!(compute_sidebar_width(120, 45), MAX_SIDEBAR_COLS);
    }

    #[test]
    fn compute_detail_pane_height_clamps_to_one_third_max() {
        let min_h = crate::app::state::MIN_DETAIL_PANE_HEIGHT;
        assert_eq!(compute_detail_pane_height(16, 1), min_h);
        assert_eq!(compute_detail_pane_height(24, 100), 8);
        assert_eq!(compute_detail_pane_height(30, 100), 10);
        assert_eq!(compute_detail_pane_height(40, 100), 13);
    }

    #[test]
    fn empty_state_messages_have_horizontal_padding() {
        let mut state = AppState::new();
        state.sync_status = crate::app::SyncStatus::Idle;
        let backend = TestBackend::new(120, 30);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal.draw(|f| render(f, &state)).expect("draw");
        let text = buffer_text(&terminal);
        assert!(
            text.contains("│ No lists yet."),
            "lists empty state should have horizontal padding"
        );
        assert!(
            text.contains("│ No repositories in this view."),
            "repos empty state should have horizontal padding"
        );
        assert!(
            text.contains("│ No repository selected."),
            "detail pane empty state should have horizontal padding"
        );
    }

    #[test]
    fn first_load_sync_shows_centered_modal_and_keeps_panes_quiet() {
        use crate::domain::{SyncPhase, SyncProgress};

        let mut state = AppState::new();
        state.sync_status = crate::app::SyncStatus::Loading;
        state.sync_progress = Some(SyncProgress {
            phase: SyncPhase::FetchingLists,
            lists_loaded: 3,
            lists_total: Some(10),
            repos_loaded: 0,
            repos_total: None,
        });
        let backend = TestBackend::new(120, 30);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal.draw(|f| render(f, &state)).expect("draw");
        let text = buffer_text(&terminal);
        assert!(text.contains("Syncing with GitHub"));
        assert!(text.contains("Syncing Star Lists... 3/10"));
        assert!(!text.contains("No lists yet."));
        assert!(!text.contains("No repositories in this view."));
        assert!(!text.contains("No repository selected."));
    }

    #[test]
    fn manual_refresh_omits_sync_modal_and_keeps_data_visible() {
        use crate::domain::Repository;

        let mut state = AppState::new();
        state.sync_status = crate::app::SyncStatus::Loading;
        state.has_synced_once = true;
        state.repos.push(Repository {
            id: "R1".to_owned(),
            name_with_owner: "org/repo-1".to_owned(),
            url: "https://github.com/org/repo-1".to_owned(),
            description: Some("desc".to_owned()),
            stargazer_count: 10,
            primary_language: Some("Rust".to_owned()),
            topics: Vec::new(),
            starred_at: "2026-01-01T00:00:00Z".to_owned(),
            updated_at: "2026-01-01T00:00:00Z".to_owned(),
            list_ids: Vec::new(),
        });
        let backend = TestBackend::new(120, 30);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal.draw(|f| render(f, &state)).expect("draw");
        let text = buffer_text(&terminal);
        assert!(!text.contains("Syncing with GitHub"));
        assert!(text.contains("org/repo-1"));
    }

    #[test]
    fn small_terminal_guard_renders_message_and_handles_zero_size() {
        let state = AppState::new();

        for (w, h) in [(59, 16), (60, 15), (20, 5), (0, 0)] {
            let backend = TestBackend::new(w, h);
            let mut terminal = Terminal::new(backend).expect("test backend");
            terminal.draw(|f| render(f, &state)).expect("draw");
            if w >= 20 && h >= 5 {
                let text = buffer_text(&terminal);
                assert!(text.contains("Terminal too small"));
            }
        }
    }

    #[test]
    fn terminal_recovers_at_minimum_usable_size() {
        let state = AppState::new();
        let backend = TestBackend::new(MIN_TERMINAL_WIDTH, MIN_TERMINAL_HEIGHT);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal.draw(|f| render(f, &state)).expect("draw");
        let text = buffer_text(&terminal);
        assert!(!text.contains("Terminal too small"));
        assert!(text.contains("gh-starry"));
        assert!(text.contains("Views"));
        assert!(text.contains("Lists"));
    }
}

# Research & Design Decisions: Modern Layout Overhaul, Top Status Header, and Responsive Resizing

**Feature**: `006-modern-layout-header-resizing`  
**Date**: 2026-12-21

## 1. Top Header Bar Layout & Responsive Rate-Limit Abbreviation

- **Decision**: Introduce a dedicated `src/ui/header.rs` module rendered as a 1-row (or 3-row bordered / 1-row sleek bar; 1-row sleek bar preserves maximum vertical space for repos) Top Header Bar at the top of `src/ui/mod.rs`. Use a 3-column horizontal `Layout` (`Length(left_w)`, `Min(0)`, `Length(right_w)`) so the left (`gh-starry · @username`) and right (Rate Limit) zones are guaranteed their exact width while the center status/sync/toast message cleanly truncates to `Min(0)` with an ellipsis if needed.
- **Rationale**: Using `ratatui::layout::Layout` with explicit `Length` constraints for left and right zones guarantees 0% horizontal clipping of the rate limit at any width `>= 60` columns. On narrow terminals (`< 90` cols), the rate limit switches from `"Rate Limit: 4980/5000"` to `"RL: 4980/5000"` (or `"4980/5k"` below `70` cols).
- **Alternatives considered**: Single `Line` with manual space padding — fragile when center text is long or contains multi-byte Unicode characters.

## 2. Rounded Borders & Visual Hierarchy

- **Decision**: Standardize all `Block::default().borders(Borders::ALL)` across `lists_pane.rs`, `repos_pane.rs`, `detail_pane.rs`, and `modal.rs` to use `.border_type(BorderType::Rounded)` via a small helper in `src/ui/theme.rs` (e.g., `theme::rounded_block(title, focused)`).
- **Rationale**: Centralizing rounded block creation in `theme.rs` eliminates duplication, guarantees visual consistency across all panes and modals, and requires zero new crates (`ratatui::widgets::BorderType::Rounded` is built-in).
- **Alternatives considered**: Setting `.border_type(BorderType::Rounded)` ad-hoc in each widget — higher risk of missing a modal or pane.

## 3. Split Left Sidebar (Views + Lists) & Sidebar Width Percentage

- **Decision**: Split the left sidebar vertically into two stacked panes:
  - Top box (`Constraint::Length(4)`): `Views` — `All Stars (N)` and `Uncategorized (N)` (2 rows + 2 border rows = 4 rows fixed height).
  - Bottom box (`Constraint::Min(3)`): `Lists` — scrollable user GitHub Star Lists (or empty-state hint when 0 lists).
  - Unified vertical navigation: Keep `AppState::selected_list_index` (0 = All Stars, 1 = Uncategorized, 2.. = user lists) unchanged in `AppState`, mapping indices `0..=1` to the `Views` box and `2..` to the `Lists` box (with `index - 2` for `ListState`).
  - Sidebar width: Add `sidebar_width_pct: u16` to `AppState` (default `30`, min `20`, max `45`, step `2`), computing actual column width as `((area.width as u32 * pct as u32) / 100).clamp(MIN_SIDEBAR_COLS, MAX_SIDEBAR_COLS)` (e.g., min `18` cols, max `52` cols) using pure integer arithmetic with zero panics.
- **Rationale**: Keeping unified `selected_list_index` preserves 100% of existing navigation, filtering, and test behavior while cleanly separating the two visual boxes. Pure integer clamping guarantees panic-free rendering at any terminal width.
- **Alternatives considered**: Separate `FocusPane::Views` and `FocusPane::Lists` variants — rejected because FR-007 requires seamless vertical navigation between Views and Lists without an extra pane-switch key.

## 4. Graceful Small-Terminal Handling (`< 60x16`)

- **Decision**: Define `pub const MIN_TERMINAL_WIDTH: u16 = 60;` and `pub const MIN_TERMINAL_HEIGHT: u16 = 16;` in `src/ui/mod.rs`. At the start of `ui::render(frame, state)`, check `area.width < MIN_TERMINAL_WIDTH || area.height < MIN_TERMINAL_HEIGHT`. If true, render a centered, panic-free "Terminal too small" message showing current (`{w}x{h}`) vs. minimum (`60x16`) dimensions and return early before rendering any panes or modals.
- **Rationale**: Prevents `ratatui` layout degeneration, overlapping borders, and unreadable widgets at tiny sizes (including `0x0`), while keeping the event loop alive so `q` and resize events continue to work.
- **Alternatives considered**: Dynamically hiding panes one by one below 60x16 — overly complex and still unusable below 16 rows.

## 5. Multi-Line Wrapped Descriptions & Repo Detail Modal

- **Decision**:
  - Bottom detail pane (`src/ui/detail_pane.rs`): Increase height from `Constraint::Length(5)` (4 detail + 1 footer) to `Constraint::Length(6)` (5 detail = 3 inner lines + 2 borders, plus 1 footer line) and use `Paragraph::wrap(Wrap { trim: true })` so repository descriptions wrap cleanly across 2–3 lines. Remove status/toast and rate-limit rendering from `detail_pane.rs` (moved to `header.rs`).
  - Repo Detail modal (`Modal::RepoDetail { scroll: u16 }` in `src/app/state.rs`): Triggered by `Action::OpenRepoDetail` (`Enter` when focused on `FocusPane::Repos`, or `i` from either main pane when a repo is selected). Supports `j`/`k`/`Up`/`Down` scrolling (`Action::ModalScrollUp`/`ModalScrollDown` or reusing `ModalListUp`/`ModalListDown`) and closes on `Esc`, `q`, `Enter`, or `i`. Renders full name, complete wrapped description, all topics, primary language, star count, Star List memberships, and URL in a centered rounded modal.
- **Rationale**: Uses `ratatui::widgets::Wrap` (zero new dependencies), preserves pure TEA state transitions in `src/app/update.rs`, and avoids any `clone()` overhead in `view()` by reading directly from `state.selected_repository()`.
- **Alternatives considered**: Third-party text-wrapping crate (`textwrap`) — unnecessary because `ratatui`'s built-in `Wrap { trim: true }` handles word wrapping cleanly.

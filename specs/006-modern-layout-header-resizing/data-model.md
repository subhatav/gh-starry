# Data Model & State Transitions: Modern Layout Overhaul, Top Status Header, and Responsive Resizing

**Feature**: `006-modern-layout-header-resizing`  
**Date**: 2026-12-21

## 1. AppState Additions (`src/app/state.rs`)

No remote GitHub GraphQL schema changes or persistent storage changes are required. All new state is pure, in-memory Elm/TEA state:

| Field / Type | Type | Default | Constraints / Invariants |
|---|---|---|---|
| `AppState::sidebar_width_pct` | `u16` | `30` | Clamped to `20..=45` (`MIN_SIDEBAR_PCT..=MAX_SIDEBAR_PCT`); step `2` (`SIDEBAR_RESIZE_STEP`). |
| `Modal::RepoDetail` | `Modal::RepoDetail { scroll: u16 }` | `scroll: 0` | Opened only when `state.selected_repository().is_some()`. `scroll` uses saturating arithmetic (`saturating_add(1)` / `saturating_sub(1)`). |

## 2. New Actions (`src/app/action.rs`)

| Action | Trigger (Normal Mode) | Pure Transition in `src/app/update.rs` |
|---|---|---|
| `Action::ResizeSidebarShrink` | `[` | `state.sidebar_width_pct = state.sidebar_width_pct.saturating_sub(SIDEBAR_RESIZE_STEP).max(MIN_SIDEBAR_PCT);` |
| `Action::ResizeSidebarGrow` | `]` | `state.sidebar_width_pct = state.sidebar_width_pct.saturating_add(SIDEBAR_RESIZE_STEP).min(MAX_SIDEBAR_PCT);` |
| `Action::OpenRepoDetail` | `Enter` (when `focus == FocusPane::Repos`) or `i` (either main pane) | If `state.selected_repository().is_some()`, set `state.modal = Modal::RepoDetail { scroll: 0 }`. Otherwise no-op. |
| `Action::FocusRepos` (or existing `FocusRight`) | `Enter` (when `focus == FocusPane::Lists`) | Switches focus to `FocusPane::Repos`. |

Inside `Modal::RepoDetail { scroll }`:
- `j` / `Down` → `Action::ModalListDown` → `scroll = scroll.saturating_add(1)`
- `k` / `Up` → `Action::ModalListUp` → `scroll = scroll.saturating_sub(1)`
- `Esc` / `q` / `Enter` / `i` → `Action::ModalCancel` → `state.modal = Modal::None`

## 3. Pure Layout Helpers (`src/ui/`)

| Helper | Location | Signature / Behavior |
|---|---|---|
| `compute_sidebar_width(total_width: u16, pct: u16) -> u16` | `src/ui/mod.rs` | Pure function computing `((total_width as u32 * pct as u32) / 100)` clamped to `MIN_SIDEBAR_COLS..=MAX_SIDEBAR_COLS` (and ensuring right pane retains at least `MIN_REPOS_COLS`). 100% unit-testable without a TTY. |
| `format_rate_limit(rl: Option<&RateLimit>, area_width: u16) -> (String, Style)` | `src/ui/header.rs` | Pure function returning full (`Rate Limit: 4980/5000`), compact (`RL: 4980/5000`), or ultra-compact (`4980/5k`) text based on available width so it never clips. |
| `rounded_block(title: &str, focused: bool) -> Block<'_>` | `src/ui/theme.rs` | Returns a `Block` with `Borders::ALL`, `BorderType::Rounded`, and consistent focus/unfocused border styling. |

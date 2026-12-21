# Data Model: UI Alignment Fixes, Resize Clamping, Sync Loader Deduplication, and Redesigned Repo Detail Modal

## State Additions (`src/app/state.rs`)

### `AppState` (extended fields)
- `terminal_width: u16` — Last known terminal width in columns (default `120` for headless tests, updated on startup and `Event::Resize`).
- `terminal_height: u16` — Last known terminal height in rows (default `40` for headless tests, updated on startup and `Event::Resize`).
- `detail_modal_size_pct: u16` — Session-persisted proportional size percentage for the Repo Detail modal.
  - Default: `DEFAULT_DETAIL_MODAL_PCT = 70`
  - Min: `MIN_DETAIL_MODAL_PCT = 50`
  - Max: `MAX_DETAIL_MODAL_PCT = 95`
  - Step: `DETAIL_MODAL_STEP_PCT = 5`

### Existing Fields Reused
- `sidebar_width_pct: u16` — Clamped dynamically to effective visual bounds `[effective_min_pct, effective_max_pct]` for `terminal_width`.
- `has_synced_once: bool` — Governs sync indicator placement (`false` → main pane only; `true` → top header bar only).
- `ModalState::RepoDetail { scroll: u16 }` — Tracks vertical scroll offset inside the Repo Detail modal (reset to `0` on open, clamped on scroll/resize).

## Actions (`src/app/action.rs`)

- `Action::ResizeModalGrow` — Triggered by `+` or `=` while `ModalState::RepoDetail` is active; increments `detail_modal_size_pct` by `DETAIL_MODAL_STEP_PCT` clamped to `MAX_DETAIL_MODAL_PCT`.
- `Action::ResizeModalShrink` — Triggered by `-` while `ModalState::RepoDetail` is active; decrements `detail_modal_size_pct` by `DETAIL_MODAL_STEP_PCT` clamped to `MIN_DETAIL_MODAL_PCT`.
- `Action::ResizeModalReset` — Triggered by `0` while `ModalState::RepoDetail` is active; resets `detail_modal_size_pct` to `DEFAULT_DETAIL_MODAL_PCT`.
- Existing `Action::ResizeSidebarGrow`, `Action::ResizeSidebarShrink`, and `Action::Resize { width, height }` updated to clamp `sidebar_width_pct` against effective visual bounds for `terminal_width`.

## Pure Helper Contracts

1. **`effective_sidebar_pct_bounds(total_width: u16) -> (u16, u16)`** (`src/ui/mod.rs` or `src/app/state.rs`):
   - Computes the exact `(min_pct, max_pct)` whose `compute_sidebar_width(total_width, pct)` spans `[min_allowed, max_allowed]` without dead overshoot.
2. **`truncate_single_line(text: &str, max_chars: usize) -> String`** (`src/ui/detail_pane.rs`):
   - Collapses newlines/control whitespace to single spaces and truncates at `max_chars` with `"..."` suffix on valid UTF-8 char boundaries (no panics on emoji/multi-byte UTF-8 or `max_chars < 3`).
3. **`compute_modal_rect(area: Rect, size_pct: u16) -> Rect`** (`src/ui/modal.rs`):
   - Computes a centered modal `Rect` from `size_pct` clamped safely within `area` (minimum usable width/height guarded against tiny terminals).

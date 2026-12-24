# Data Model: Repo Details Pane Resizing, Restored Modal Topics, and Generic Modal Behavior

**Feature**: `015-details-pane-generic-modals`  
**Date**: 2026-12-22

## `AppState` Changes (`src/app/state.rs`)

### Removed Constants & Fields
- `DEFAULT_REPO_DETAIL_WIDTH_PCT`, `MIN_REPO_DETAIL_WIDTH_PCT`, `MAX_REPO_DETAIL_WIDTH_PCT`
- `MIN_REPO_DETAIL_HEIGHT_PCT`, `MAX_REPO_DETAIL_HEIGHT_PCT`, `DEFAULT_REPO_DETAIL_HEIGHT_PCT`, `REPO_DETAIL_RESIZE_STEP_PCT`
- `AppState::repo_detail_width_pct`
- `AppState::repo_detail_height_pct`

### Added Constants & Fields
- `DEFAULT_DETAIL_PANE_HEIGHT: u16 = 5` (includes 2 border rows + 3 inner rows)
- `MIN_DETAIL_PANE_HEIGHT: u16 = 4` (includes 2 border rows + 2 inner rows)
- `DETAIL_PANE_RESIZE_STEP: u16 = 1`
- `AppState::detail_pane_height: u16` (initialized to `DEFAULT_DETAIL_PANE_HEIGHT`)

### `ModalState::RepoDetail` Simplification
- Before: `RepoDetail { scroll: u16, width_pct: u16, height_pct: Option<u16> }` (or reading from `AppState`)
- After: `RepoDetail { scroll: u16 }` — identical shape to `ListDetail { scroll: u16 }` and `Help { scroll: u16 }`.

## `Action` Changes (`src/app/action.rs`)

### Removed Variants
- `ResizeModalWiden`
- `ResizeModalNarrow`
- `ResizeModalGrowHeight`
- `ResizeModalShrinkHeight`
- `ResizeModalReset`

### Added Variants
- `ResizeDetailPaneShrink` (bound to `{`)
- `ResizeDetailPaneGrow` (bound to `}`)
- `ResetPaneSizes` (bound to `|`, resets both `sidebar_width_pct` and `detail_pane_height` to their defaults)

## Layout & Generic Modal Types (`src/ui/mod.rs`, `src/ui/modal/mod.rs`)

- `compute_detail_pane_height(terminal_height: u16, requested: u16) -> u16`: Pure function returning the clamped bottom Repo Details Pane height (excluding the 1-row ribbon), guaranteeing at least `MIN_WORKSPACE_HEIGHT` rows for the 2-pane workspace above.
- `compute_pane_page_sizes(terminal_height: u16, detail_pane_height: u16) -> (usize, usize)`: Updated to subtract the dynamic `detail_pane_height + 2` (header + ribbon) instead of hardcoded `7`.
- `render_scrollable_modal(frame, title, lines, scroll, footer)`: Shared generic modal renderer in `src/ui/modal/mod.rs` handling content-fit sizing, safe terminal clamping, rounded border framing, scroll indicator, and optional pinned footer.

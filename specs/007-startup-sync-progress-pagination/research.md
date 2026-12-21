# Research: Engaging Startup Sync Progress and Dynamic Pane Pagination

**Feature**: `007-startup-sync-progress-pagination`  
**Date**: 2026-12-21

## Decision 1: Immediate TUI Launch & Non-Blocking Sync

- **Decision**: Enter alternate screen and render the first TUI frame immediately on startup, dispatching `Effect::FetchAll` asynchronously via `tokio::spawn` while keeping the main event loop responsive to `Event::Key`, `Event::Resize`, and `Action::Tick`.
- **Rationale**: Prevents any blank or frozen terminal on launch regardless of star count or network latency, and guarantees `q` / `Ctrl+C` exits cleanly and restores terminal state immediately.
- **Alternatives considered**:
  - Blocking pre-TUI `fetch_all().await` with a stdout spinner: rejected because it delays TUI rendering and violates FR-001.

## Decision 2: Incremental Sync Progress Reporting

- **Decision**: Add `GitHubClient::fetch_all_with_progress` accepting a progress callback / `mpsc::UnboundedSender<SyncProgress>`, emitting `Action::SyncProgress(SyncProgress)` after each GraphQL page of Star Lists and starred repositories. Keep `fetch_all()` as a thin no-op wrapper for existing callers/tests.
- **Rationale**: Preserves clean separation between `src/github/` and `src/app/` (TEA architecture) without adding any new crates.
- **Alternatives considered**:
  - Shared `Arc<Mutex<SyncProgress>>` polled by UI: rejected because it violates Elm/TEA unidirectional state flow (`Action -> pure update() -> view()`).

## Decision 3: Deterministic Spinner Animation via `Action::Tick`

- **Decision**: Use a 10-frame Braille spinner (`⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏`) indexed by `spinner_frame: usize` in `AppState`, incremented by `Action::Tick` every 100ms while `sync_status == SyncStatus::Loading`.
- **Rationale**: Keeps `update()` and `view()` 100% pure and deterministic in unit tests (no `Instant::now()` inside `view()`).
- **Alternatives considered**:
  - Wall-clock `Instant::now()` inside `view()`: rejected because it breaks deterministic `TestBackend` snapshot/assertion testing.

## Decision 4: Pure Dynamic Pagination & Viewport Geometry

- **Decision**: Implement pure `PaginationInfo` and `compute_pagination(total_items, selected_index, visible_rows)` in `src/domain/pagination.rs` (zero I/O, 100% unit-testable). Compute exact pane visible row heights from terminal dimensions via a pure helper `compute_pane_page_sizes(terminal_height: u16) -> (usize, usize)` and feed them into `AppState` via `Action::ViewportResized { lists_page_size, repos_page_size }` on startup and on `Event::Resize`.
- **Rationale**: `AppState` always knows the exact visible row height for `Action::PageDown` / `Action::PageUp` without mutating state inside `view()`. Slicing rendered rows to the current page window (`range_start - 1 .. range_end`) also eliminates unnecessary allocations for off-screen items.
- **Alternatives considered**:
  - Fixed page size (e.g., 25 rows): rejected because it breaks on terminal resize and violates FR-007/FR-009.
  - Mutating `AppState` inside `view()`: rejected because it violates Elm/TEA purity.

## Decision 5: Responsive Border Page Indicator

- **Decision**: Render the page indicator as a right-aligned title on each pane's `Block` (`title_top(Line::from(...).right_aligned())`), formatted by a pure `format_page_indicator(info: &PaginationInfo, available_width: usize) -> Option<String>` helper that gracefully abbreviates (`Page 1/4 · 1-25 of 92` -> `P1/4 · 1-25/92` -> `P1/4`) on narrow panes and omits the indicator when `total_items == 0`.
- **Rationale**: Native `ratatui` `Block::title_top` with right alignment keeps the left pane title and right pagination indicator cleanly separated without custom border-drawing math or border corruption.
- **Alternatives considered**:
  - Appending pagination to the left title string: rejected because long list names or filter suffixes would push the page indicator off-screen.

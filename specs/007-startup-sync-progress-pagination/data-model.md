# Data Model: Engaging Startup Sync Progress and Dynamic Pane Pagination

**Feature**: `007-startup-sync-progress-pagination`  
**Date**: 2026-12-21

## Entities

### 1. `SyncPhase` (`src/domain/models.rs` or `src/app/state.rs`)

Represents the current stage of a GitHub sync operation.

| Variant | Description |
|---------|-------------|
| `Connecting` | Initial state before the first GraphQL response arrives |
| `FetchingLists` | Fetching paginated Star Lists (`user.lists`) |
| `FetchingRepos` | Fetching paginated starred repositories (`user.starredRepositories`) |

### 2. `SyncProgress` (`src/domain/models.rs` or `src/app/state.rs`)

Live progress snapshot emitted during initial sync and manual refresh.

| Field | Type | Constraints / Notes |
|-------|------|---------------------|
| `phase` | `SyncPhase` | Current sync stage |
| `lists_loaded` | `usize` | Number of Star Lists fetched so far |
| `lists_total` | `Option<usize>` | Total Star Lists count if reported by GraphQL `totalCount` |
| `repos_loaded` | `usize` | Number of starred repositories fetched so far |
| `repos_total` | `Option<usize>` | Total starred repositories count if reported by GraphQL `totalCount` |

**Formatting**:
- Example: `Syncing Star Lists... 4/12 | Starred repos: 140 loaded`
- When `lists_total` is `None`: `Syncing Star Lists... 4 loaded`
- When `repos_total` is `Some(total)`: `Starred repos: 140/320`

### 3. `PaginationInfo` (`src/domain/pagination.rs`)

Pure computed pagination state for any scrollable list or table pane.

| Field | Type | Constraints / Notes |
|-------|------|---------------------|
| `current_page` | `usize` | 1-based (`0` when `total_items == 0`) |
| `total_pages` | `usize` | `ceil(total_items / page_size)` (`0` when `total_items == 0`) |
| `page_size` | `usize` | `visible_rows.max(1)` — never `0` |
| `range_start` | `usize` | 1-based index of first visible item on current page (`0` when empty) |
| `range_end` | `usize` | 1-based inclusive index of last visible item on current page (`0` when empty) |
| `total_items` | `usize` | Total items in the pane |

**Invariants**:
- If `total_items == 0`: `current_page == 0`, `total_pages == 0`, `range_start == 0`, `range_end == 0`.
- If `total_items > 0`:
  - `1 <= current_page <= total_pages`
  - `1 <= range_start <= range_end <= total_items`
  - `range_end - range_start + 1 <= page_size`
  - `selected_index.min(total_items - 1)` falls within `(range_start - 1)..range_end`.

### 4. `AppState` Additions (`src/app/state.rs`)

| Field | Type | Default | Notes |
|-------|------|---------|-------|
| `sync_progress` | `Option<SyncProgress>` | `None` | Populated while `sync_status == SyncStatus::Loading`; cleared on success/error |
| `spinner_frame` | `usize` | `0` | Incremented on `Action::Tick` while loading; wraps modulo `SPINNER_FRAMES.len()` |
| `has_synced_once` | `bool` | `false` | Distinguishes initial startup sync (loading state in Repos pane) from manual refresh (keeps existing data visible) |
| `lists_page_size` | `usize` | `10` | Updated dynamically on startup & terminal resize |
| `repos_page_size` | `usize` | `20` | Updated dynamically on startup & terminal resize |

### 5. `Action` Additions (`src/app/action.rs`)

| Variant | Trigger | Effect in `update()` |
|---------|---------|----------------------|
| `Tick` | 100ms interval in main loop | Advances `spinner_frame` when `sync_status == SyncStatus::Loading` |
| `SyncProgress(SyncProgress)` | Background `FetchAll` page completion | Updates `state.sync_progress = Some(progress)` |
| `ViewportResized { lists_page_size: usize, repos_page_size: usize }` | Startup + `Event::Resize` | Updates `lists_page_size` and `repos_page_size` (each `.max(1)`) |
| `PageDown` | `KeyCode::PageDown` (normal mode) | Advances selection in focused pane by its `page_size`, clamped to last item |
| `PageUp` | `KeyCode::PageUp` (normal mode) | Moves selection in focused pane back by its `page_size`, clamped to `0` |

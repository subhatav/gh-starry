# Data Model: Sorting and Reordering Star Lists on GitHub.com

**Feature**: `003-sort-reorder-push` | **Date**: 2026-12-20

## Domain Sorting & Reorder Types (`src/domain/sort.rs`)

### `SortMode`
- `Stars` — Descending by `Repository.stargazer_count` (tie-break: `name_with_owner` asc).
- `Updated` — Descending by `Repository.updated_at` (ISO-8601 lexicographical).
- `Name` — Ascending by `Repository.name_with_owner` (ASCII case-insensitive).
- `Language` — Ascending by `Repository.primary_language` (`None` sorted last; tie-break: `name_with_owner` asc).
- `StarredAt` — Descending by `Repository.starred_at` (ISO-8601 lexicographical).

### `ReorderPlan`
- `list_id: String` — Target `StarList.id`.
- `moves: Vec<String>` — Ordered repository IDs to remove and re-add (forward target order).
- `total_api_calls: usize` — Always `moves.len() * 2`.

## Application State Extensions (`src/app/state.rs`)

### `PushProgress`
- `list_id: String`
- `list_name: String`
- `completed: usize`
- `total: usize`
- `current_repo: String`

### `ModalState` Additions
- `SortPicker { selected: usize }`
- `ConfirmPush { list_id: String, list_name: String, moves: Vec<String>, total_api_calls: usize }`
- `PushInProgress(PushProgress)`
- `ConfirmQuit { dirty_count: usize }`

### `AppState` Additions
- `staged_orders: HashMap<String, Vec<String>>` — Map of `list_id -> staged repo_ids` for dirty
  Star Lists only (entry removed automatically when equal to `StarList.repo_ids`).

## New Actions & Effects (`src/app/action.rs`)

### `Action` Additions
- `OpenSortPicker` (`s`)
- `ReverseOrder` (`S`)
- `MoveRepoDown` (`J`)
- `MoveRepoUp` (`K`)
- `UndoOrder` (`u`)
- `OpenPushConfirm` (`P`)
- `PushProgressUpdate(PushProgress)`
- `PushCompleted { list_id: String, moved: usize, total: usize, refreshed_repo_ids: Option<Vec<String>>, rate_limit: Option<RateLimit>, error: Option<String> }`

### `Effect` Additions
- `PushListOrder { list_id: String, list_name: String, moves: Vec<(String, String, Vec<String>)>, delay_ms: u64 }`
  where each move tuple is `(repo_id, name_with_owner, other_list_ids_without_target)`.

### Invariants
1. `staged_orders` never contains an entry whose `Vec<String>` equals the synced `StarList.repo_ids`.
2. `visible_repos()` for `SidebarEntry::List(idx)` reads from `staged_orders.get(&list.id)` if
   present, otherwise `list.repo_ids`.
3. Pressing `q` when `!staged_orders.is_empty()` opens `ModalState::ConfirmQuit` instead of setting
   `should_quit = true` immediately.
4. `PushCompleted` always clears `staged_orders` for `list_id` when `refreshed_repo_ids` is `Some`,
   and updates `StarList.repo_ids` to the freshly fetched GitHub order.

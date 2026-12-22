# Data Model & View-Model Transitions: Right-Pane Pagination Placement & Sync Mutation Guard

**Feature**: `016-pagination-placement-sync-guard`  
**Date**: 2026-12-22

## Existing Entities Used (No Schema Changes)

### `SyncStatus` & First-Load Helper (`src/app/state.rs`)
- `Idle`: Normal interactive mode; all mutations allowed.
- `Loading`: Sync in progress (startup or manual refresh); all mutations blocked.
- `Error(String)`: Sync failed; app is not syncing, mutations allowed again.
- `AppState::is_first_load_syncing(&self) -> bool`: Returns `self.sync_status == SyncStatus::Loading && self.lists.is_empty() && self.repos.is_empty()`.
  - When `true`: centered Sync modal overlay is rendered via `src/ui/modal/mod.rs` and background panes (`Lists`, `Repos`, `Details`) render quiet/blank (no empty-state prompts or duplicated `"Syncing..."` text).
  - When `false` and `sync_status == SyncStatus::Loading` (manual refresh): no Sync modal overlay; sync status shown only in top header bar; `RibbonContext::Syncing` active; mutation guard active.

### `Toast` (`src/app/state.rs`)
- `Toast::info("Sync in progress — mutations are disabled until sync finishes")` emitted when any blocked mutation action is dispatched while `SyncStatus::Loading`.

## View-Model Extensions

### `RibbonContext` (`src/ui/detail_pane.rs`)
New variant:
- `Syncing` — Selected when `state.sync_status == SyncStatus::Loading`.
  - Priority: Highest in `RibbonContext::from_state(state)` so mutation hints never appear during sync even if focus is on Lists, Repos, MultiSelect, or UnsavedOrder.
  - Items: Read-only actions only (`[j/k] Navigate`, `[Tab] Pane`, `[q] Quit`, plus trailing `[?] Help`).

## State Transition Rules (`src/app/update.rs`)

| Action | Condition | State Change | Effects |
|--------|-----------|--------------|---------|
| `OpenCreateListModal`, `OpenEditListModal`, `OpenDeleteListModal`, `OpenManageListsModal`, `OpenSortPicker`, `OpenPushConfirm` | `sync_status == Loading` | `modal` unchanged (`None`), `toast` set to sync-guard info toast | `[]` |
| `ReverseOrder`, `MoveRepoDown`, `MoveRepoUp`, `ResetOrder` | `sync_status == Loading` | Reorder/staged state unchanged, `toast` set to sync-guard info toast | `[]` |
| `ModalConfirm` (when `modal` is a mutating modal) | `sync_status == Loading` | No mutation applied, `toast` set to sync-guard info toast | `[]` |
| Any of the above | `sync_status != Loading` | Existing normal behavior | Existing normal effects |
| Read-only actions (`MoveDown`, `MoveUp`, `PageDown`, `PageUp`, `ToggleFocus`, `FocusLists`, `FocusRepos`, `Resize*`, `ToggleHelp`, `StartFilter`, `Quit`, etc.) | `sync_status == Loading` | Normal read-only behavior | Normal read-only effects |

# Data Model: Star List CRUD and Multi-List Repo Organization

**Feature**: `002-list-crud-organization` | **Date**: 2026-12-20

## New Application State Types (`src/app/state.rs`)

### `ToastKind`
- `Info` — Neutral status notification.
- `Success` — Confirmation after a remote mutation succeeds.
- `Error` — Validation or remote mutation failure.

### `Toast`
- `kind: ToastKind`
- `message: String` — Non-empty, single-line human-readable message.

### `TriState`
- `Checked` — All target repositories belong to (or will be added to) this Star List.
- `Indeterminate` — Some target repositories belong; untouched on save.
- `Unchecked` — No target repositories belong to (or will be removed from) this Star List.

### `ListCheckbox`
- `list_id: String` — Target `StarList.id`.
- `list_name: String` — Display name of the Star List.
- `state: TriState` — Current checkbox state in the modal.

### `ModalState`
- `None` — No modal open; normal 2-pane navigation active.
- `CreateList { name: String, validation_error: Option<String> }`
- `RenameList { list_id: String, original_name: String, name: String, validation_error: Option<String> }`
- `ConfirmDeleteList { list_id: String, list_name: String, repo_count: usize }`
- `ManageLists { target_repo_ids: Vec<String>, entries: Vec<ListCheckbox>, selected: usize }`

### `AppState` Additions
- `selected_repo_ids: HashSet<String>` — Multi-selected repository IDs in the Repos pane.
- `modal: ModalState` — Currently active modal overlay.
- `toast: Option<Toast>` — Latest transient status/toast notification.
- `mutation_in_flight: bool` — Guards against concurrent remote mutations.

## New Actions & Effects (`src/app/action.rs`)

### `Action` Additions
- `ToggleMultiSelect` (`Space` in Repos pane)
- `ClearMultiSelect` (`Esc` in Repos pane when no modal is open)
- `OpenCreateListModal` (`n` in Lists pane)
- `OpenRenameListModal` (`R` in Lists pane)
- `OpenDeleteListModal` (`D` in Lists pane)
- `OpenManageListsModal` (`m` in Repos pane)
- `ModalChar(char)` / `ModalBackspace`
- `ModalMoveDown` / `ModalMoveUp` / `ModalToggle` (`Space` in ManageLists)
- `ModalConfirm` (`Enter`) / `ModalCancel` (`Esc`)
- `ListCreated(StarList)`
- `ListRenamed(StarList)`
- `ListDeleted(String)` (deleted `list_id`)
- `BatchMembershipsCompleted { updated: Vec<(String, Vec<String>)>, error: Option<String> }`
- `MutationFailed(String)`

### `Effect` Additions
- `CreateList { name: String }`
- `RenameList { list_id: String, name: String }`
- `DeleteList { list_id: String }`
- `UpdateRepoMemberships { updates: Vec<(String, Vec<String>)> }`

### Invariants
1. `selected_repo_ids` is cleared whenever `selected_sidebar` changes or a batch update succeeds.
2. When `modal != ModalState::None`, non-modal navigation/mutation actions are ignored.
3. `mutation_in_flight == true` blocks new mutation effects until the active mutation resolves.
4. `CreateList` and `RenameList` trim `name` and reject empty strings inline with zero effects.
5. `ListDeleted(list_id)` removes `list_id` from `AppState.lists` and from every
   `Repository.list_ids`, then calls `clamp_selections()`.

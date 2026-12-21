# Data Model: Full Star List Editing, macOS-Friendly Shortcuts, and Top-Bar Mode Badges

**Feature**: `specs/010-edit-list-mode-badges/spec.md`  
**Date**: 2026-12-21

## Domain Models (`src/domain/models.rs`)

### `StarList`
```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StarList {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub is_private: bool,
    /// Ordered repository node IDs as returned by GitHub GraphQL.
    pub repo_ids: Vec<String>,
}
```
- **Validation**: `name` must be non-empty after trimming when creating or updating. `description` is normalized (`trimmed.is_empty()` → `None`, otherwise `Some(trimmed)`).
- **Default**: Existing test helpers default `is_private: false`.

## Application State (`src/app/state.rs`)

### `EditListField`
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditListField {
    Name,
    Description,
    Privacy,
}
```
- **Transitions**:
  - `Tab` / `Down`: `Name → Description → Privacy → Name`
  - `Shift+Tab` / `Up`: `Name → Privacy → Description → Name`

### `ModalState::EditList` (evolves `ModalState::RenameList`)
```rust
EditList {
    list_id: String,
    name: String,
    description: String,
    is_private: bool,
    focused_field: EditListField,
    error: Option<String>,
}
```
- **Pre-population**: On `Action::OpenEditListModal` (`c`), populated from the currently selected `StarList`:
  - `list_id = list.id.clone()`
  - `name = list.name.clone()`
  - `description = list.description.clone().unwrap_or_default()`
  - `is_private = list.is_private`
  - `focused_field = EditListField::Name`
  - `error = None`

## Actions & Effects (`src/app/action.rs`)

- **Actions**:
  - `ModalNextField` (`Tab` / `Down` in `EditList`)
  - `ModalPrevField` (`Shift+Tab` / `Up` in `EditList`)
  - `ModalToggle` (already exists — `Space` when `focused_field == EditListField::Privacy` flips `is_private`)
  - `OpenEditListModal` (or keep `OpenRenameListModal` renamed cleanly to `OpenEditListModal`)
  - `PageDown` / `PageUp` (now triggered by `Ctrl+d`/`Ctrl+u` in addition to `PgDn`/`PgUp`)
  - `ModalPageDown` / `ModalPageUp` (now triggered by `Ctrl+d`/`Ctrl+u` in addition to `PgDn`/`PgUp`)
- **Effects**:
  - `Effect::UpdateList { list_id: String, name: String, description: Option<String>, is_private: bool }` (evolves `Effect::RenameList`)

## GraphQL DTOs (`src/github/queries.rs`)

- `UserListNodeDto`: add `#[serde(rename = "isPrivate", default)] pub is_private: bool`
- `MutatedListDto`: add `#[serde(rename = "isPrivate", default)] pub is_private: bool`
- `UPDATE_USER_LIST_MUTATION`:
  ```graphql
  mutation UpdateUserList($listId: ID!, $name: String!, $description: String, $isPrivate: Boolean!) {
    updateUserList(input: { listId: $listId, name: $name, description: $description, isPrivate: $isPrivate }) {
      list {
        id
        name
        description
        isPrivate
      }
    }
  }
  ```
- `CREATE_USER_LIST_MUTATION` & `FETCH_USER_LISTS_QUERY`: include `isPrivate` in the returned `UserList` selection set.

## UI View Models (`src/ui/header.rs`, `src/ui/detail_pane.rs`)

- **Top Header Mode Pills**: Derived directly from `&AppState` (zero allocations beyond pill formatting):
  - `selected_count = state.selected_repo_ids.len()` → `● {selected_count} SELECTED` when `> 0`
  - `is_dirty = state.active_list_is_dirty()` → `● UNSAVED ORDER` when `true`
- **Bottom Ribbon (`RibbonContext`)**:
  - Adds `SelectionAndUnsaved { count: usize }` (or composes active mode actions) so both modes' primary actions (`[m] Assign`, `[Esc] Clear`, `[p] Push`, `[u] Undo`) and core working actions (`[Enter/i] Detail`) remain visible.

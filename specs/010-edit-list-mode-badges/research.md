# Research: Full Star List Editing, macOS-Friendly Shortcuts, and Top-Bar Mode Badges

**Feature**: `specs/010-edit-list-mode-badges/spec.md`  
**Date**: 2026-12-21

## 1. GitHub GraphQL `updateUserList` & `UserList` Schema

- **Decision**: Extend `FETCH_USER_LISTS_QUERY`, `CREATE_USER_LIST_MUTATION`, and `UPDATE_USER_LIST_MUTATION` to include `isPrivate` (and pass `$description: String` and `$isPrivate: Boolean` in `UPDATE_USER_LIST_MUTATION`).
- **Rationale**: GitHub's GraphQL `UpdateUserListInput` accepts `listId: ID!`, `name: String`, `description: String`, and `isPrivate: Boolean`. `UserList` exposes `id`, `name`, `description`, and `isPrivate: Boolean!`. Adding `is_private: bool` (with `#[serde(default)]` on DTOs for resilient deserialization) to `StarList` and `MutatedListDto` / `UserListNodeDto` keeps GitHub.com as the single source of truth (Constitution II) with zero new dependencies.
- **Alternatives considered**:
  - Keeping `RenameList` name-only and adding a separate modal for privacy/description — rejected because editing all 3 fields in a single cohesive Edit List modal (`c`) matches GitHub's own Edit List UX and avoids extra keybindings.

## 2. Edit List Multi-Field Modal Architecture (TEA)

- **Decision**: Replace or evolve `ModalState::RenameList` into `ModalState::EditList` (or expand `RenameList` fields) with:
  - `list_id: String`
  - `name: String`
  - `description: String`
  - `is_private: bool`
  - `focused_field: EditListField` (`Name | Description | Privacy`)
  - `error: Option<String>`
- **Rationale**: Fits cleanly into existing `src/app/state.rs`, `src/app/modal_update.rs`, and `src/ui/modal.rs` Elm/TEA patterns. `Tab` / `Shift+Tab` / `Up` / `Down` cycle `focused_field`; `Space` toggles `is_private` when `Privacy` is focused (and inserts space when `Name` or `Description` is focused); `Enter` validates non-empty trimmed `name` and emits `Effect::UpdateList { list_id, name, description, is_private }`.
- **Alternatives considered**:
  - Adding a third-party form widget crate (e.g., `tui-input`) — rejected per Constitution II (zero new crates unless justified; existing `ModalInputChar` / `ModalBackspace` handling is already clean, panic-free, and UTF-8 safe).

## 3. macOS Keybinding Labels & Universal Pagination

- **Decision**:
  - Add a tiny pure helper `pub const fn reorder_key_label() -> &'static str` (or `modifier_key_label()`) in `src/ui/mod.rs` (or `src/ui/theme.rs`) using `if cfg!(target_os = "macos") { "Opt" } else { "Alt" }`, plus a testable `format_reorder_hint(is_macos: bool) -> &'static str` returning `"Opt+↑/↓"` vs `"Alt+↑/↓"` (and `"Opt+Up / Opt+Dn"` vs `"Alt+Up / Alt+Dn"` in Help).
  - Bind `Ctrl+d` → `Action::PageDown` (and `Action::ModalPageDown` in scrollable modals) and `Ctrl+u` → `Action::PageUp` (and `Action::ModalPageUp` in scrollable modals) in `src/main.rs` (`map_key_to_action`), alongside existing `KeyCode::PageDown` and `KeyCode::PageUp`.
- **Rationale**: `cfg!(target_os = "macos")` is a compile-time constant with zero runtime overhead and zero allocations in `view()`. `Ctrl+d` / `Ctrl+u` are universal Vim/terminal pagination shortcuts that work on every MacBook keyboard without `PgUp`/`PgDn` and do not collide with any existing binding (`Ctrl+c` is quit).
- **Alternatives considered**:
  - Using `,` and `.` for pagination — not chosen as primary because `Ctrl+d` / `Ctrl+u` is standard in TUIs and works consistently in both main list and scrollable modals (Help, Repo Detail, Assign Lists) without interfering with text inputs.

## 4. Top-Bar Mode Badges & Bottom Ribbon De-crowding

- **Decision**:
  - Surface active modes as high-contrast status pills in `src/ui/header.rs` (Top Header Bar):
    - `● N SELECTED` when `!state.selected_repo_ids.is_empty()`
    - `● UNSAVED ORDER` when the active Star List has staged reorder changes (`state.active_list_is_dirty()`)
  - Render mode pills in the center zone of `header::render` (with graceful priority/truncation when a transient toast, saving indicator, or narrow terminal width is active).
  - Update `src/ui/detail_pane.rs` (`build_ribbon_line`) so that:
    - In `SelectionMode`: omits the redundant `N selected |` prefix (now in the Top Header Bar) and shows `[m] Assign`, `[Space] Toggle`, `[Esc] Clear` **alongside** core working actions `[Enter/i] Detail`, `[o] Open`, `[?] Help`.
    - In `UnsavedOrder`: omits the redundant `UNSAVED ORDER |` prefix (now in the Top Header Bar) and shows `[p] Push`, `[u] Undo`, `[Opt/Alt+↑/↓] Reorder`, `[Enter/i] Detail`, `[s] Sort`, `[?] Help`.
    - When both modes are active simultaneously, both pills render in the Top Header Bar (`● N SELECTED  ● UNSAVED ORDER`) and the bottom ribbon shows `[m] Assign`, `[Esc] Clear`, `[p] Push`, `[u] Undo`, `[Enter/i] Detail`.
- **Rationale**: Keeps the bottom keybinding ribbon uncluttered, preserves visibility of working shortcuts (`Enter`/`i`), and provides unmistakable high-contrast mode visibility in the top header bar with zero extra heap allocations in `view()`.
- **Alternatives considered**:
  - Adding a second footer row — rejected because it sacrifices vertical viewport space for repository rows.

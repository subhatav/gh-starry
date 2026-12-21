# Tasks: Full Star List Editing, macOS-Friendly Shortcuts, and Top-Bar Mode Badges

**Input**: Design documents from `/specs/010-edit-list-mode-badges/`  
**Prerequisites**: `plan.md` (required), `spec.md` (required), `research.md`, `data-model.md`, `quickstart.md`

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., `US1`, `US2`, `US3`)
- Include exact file paths in descriptions

---

## Phase 1: User Story 1 - Full Star List Editing (Name, Description, Privacy) (Priority: P1)  MVP

**Goal**: Allow users to edit a Star List's Name, Description, and Private/Public visibility in a single 3-field Edit List modal (`c`), backed by GitHub GraphQL `isPrivate` and `description` fetch & update.

**Independent Test**: Open Edit List (`c`) on a Star List, verify all 3 fields are pre-populated, navigate fields (`Tab`/`Shift+Tab`/`Up`/`Down`), edit Name & Description, toggle Privacy (`Space`), submit (`Enter`), and verify empty Name validation + GraphQL payload/state updates.

- [X] T001 [P] [US1] Add `is_private: bool` to `StarList` (per `data-model.md` `StarList.is_private`) in `src/domain/models.rs` and update existing struct literals in tests
- [X] T002 [P] [US1] Update `FETCH_USER_LISTS_QUERY`, `CREATE_USER_LIST_MUTATION`, `UPDATE_USER_LIST_MUTATION`, `UserListNodeDto`, and `MutatedListDto` to fetch/serialize/deserialize `isPrivate` and pass `$description` and `$isPrivate` in `src/github/queries.rs`
- [X] T003 [US1] Update `GitHubClient::fetch_all_lists`, `create_user_list`, and `update_user_list` (accepting `list_id`, `name`, `description: Option<&str>`, `is_private: bool`) in `src/github/client.rs`
- [X] T004 [US1] Add `EditListField` (`Name | Description | Privacy`) and evolve `ModalState::RenameList` into `ModalState::EditList` (per `data-model.md` `ModalState::EditList`) in `src/app/state.rs`
- [X] T005 [US1] Add `Action::ModalNextField`, `Action::ModalPrevField`, evolve `OpenRenameListModal` / `Effect::RenameList` into `OpenEditListModal` / `Effect::UpdateList { list_id, name, description, is_private }` in `src/app/action.rs`
- [X] T006 [US1] Implement multi-field navigation, per-field text editing/backspace, `Space` privacy toggle, non-empty trimmed name validation (per `data-model.md` `StarList.name` and `StarList.description`), and `Effect::UpdateList` submission in `src/app/modal_update.rs` and `src/app/update.rs`
- [X] T007 [US1] Wire `EditList` keybindings (`Tab`, `BackTab`, `Up`, `Down`, `Space` on Privacy, `Enter`, `Esc`) and `Effect::UpdateList` execution in `src/main.rs`
- [X] T008 [US1] Render the 3-field `EditList` modal (Name input, Description input, Public/Private toggle with active-field highlight and inline validation error) in `src/ui/modal.rs`
- [X] T009 [US1] Add unit tests covering `EditList` pre-population, field navigation, privacy toggle, empty-name validation, description clearing, and GraphQL DTO deserialization (`isPrivate`) in `src/app/update.rs` and `src/github/queries.rs`

**Checkpoint**: User Story 1 is independently functional and testable.

---

## Phase 2: User Story 3 - Top-Bar Mode Badges for Unsaved Order & Selection Mode (Priority: P1)

**Goal**: Surface Selection Mode (`● N SELECTED`) and Unsaved Order Mode (`● UNSAVED ORDER`) as high-contrast status pills in the Top Header Bar, keeping the Bottom Keybinding Ribbon uncluttered with working actions (`[Enter/i] Detail`) visible alongside mode actions.

**Independent Test**: Render `header::render` and `detail_pane::render` with `TestBackend` across idle, Selection Mode, Unsaved Order Mode, both modes active simultaneously, and 80-col narrow viewports.

- [X] T010 [P] [US3] Add high-contrast mode badge pill styles (`selection_badge()`, `unsaved_badge()`) in `src/ui/theme.rs` and add `AppState::active_list_is_dirty(&self) -> bool` helper in `src/app/state.rs`
- [X] T011 [US3] Render `● N SELECTED` and `● UNSAVED ORDER` status pills in the Top Header Bar center zone with graceful priority/truncation alongside transient toasts/sync status in `src/ui/header.rs`
- [X] T012 [US3] Refactor `RibbonContext` and `build_ribbon_line` in `src/ui/detail_pane.rs` to remove redundant mode-status prefixes and show `[Enter/i] Detail` alongside mode actions (`[m] Assign`, `[Esc] Clear`, `[p] Push`, `[u] Undo`) for single and combined active modes
- [X] T013 [US3] Add `TestBackend` rendering tests verifying Top Header mode pills (none, selection, unsaved, both, narrow 80-col) and de-crowded Bottom Ribbon output in `src/ui/header.rs` and `src/ui/detail_pane.rs`

**Checkpoint**: User Story 3 is independently functional and testable.

---

## Phase 3: User Story 2 - macOS-Friendly Keybinding Labels & Universal Pagination (Priority: P2)

**Goal**: Display `Opt+↑/↓` on macOS (`Alt+↑/↓` elsewhere) in the Bottom Ribbon and Help modal (`?`), and bind `Ctrl+d` / `Ctrl+u` as universal pagination shortcuts alongside `PgDn` / `PgUp`.

**Independent Test**: Verify platform reorder label helper returns `Opt+↑/↓` on macOS and `Alt+↑/↓` on non-macOS, verify `Ctrl+d` / `Ctrl+u` map to `PageDown` / `PageUp` (and `ModalPageDown` / `ModalPageUp` in scrollable modals), and verify Help modal (`?`) documents both.

- [X] T014 [P] [US2] Add pure platform reorder key label helpers (`reorder_key_hint(is_macos: bool)` / `reorder_help_hint(is_macos: bool)` with `cfg!(target_os = "macos")` wrappers) in `src/ui/theme.rs` and use them in `src/ui/detail_pane.rs` and `src/ui/modal.rs`
- [X] T015 [P] [US2] Bind `Ctrl+d` → `Action::PageDown` / `Action::ModalPageDown` and `Ctrl+u` → `Action::PageUp` / `Action::ModalPageUp` in `map_key_to_action` in `src/main.rs` (ensuring modals take precedence over background scrolling) and document `Ctrl+u / Ctrl+d` alongside `PgUp / PgDn` in Help modal (`?`) in `src/ui/modal.rs`
- [X] T016 [US2] Add unit tests verifying `Opt+` vs `Alt+` platform label formatting and `Ctrl+d` / `Ctrl+u` key mapping in main view and scrollable modals in `src/ui/theme.rs` and `src/main.rs`

**Checkpoint**: User Story 2 is independently functional and testable.

---

## Phase 4: Polish & Mandatory Quality Gates

- [X] T017 Run all 4 Constitution V quality gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) and verify zero warnings, zero failures, and zero unused dependencies

---

## Dependencies & Execution Order

- **Phase 1 (US1)**: `T001` and `T002` can run in parallel → `T003` → `T004` → `T005` → `T006` → `T007` & `T008` → `T009`.
- **Phase 2 (US3)**: Independent of US1; `T010` → `T011` & `T012` → `T013`.
- **Phase 3 (US2)**: Independent of US1; `T014` and `T015` can run in parallel → `T016` (touches `src/ui/detail_pane.rs` and `src/ui/modal.rs`, so run after `T008`/`T012` to avoid merge friction).
- **Phase 4 (Polish)**: `T017` runs after Phases 1–3 complete.

## Implementation Strategy

- **MVP First**: Phase 1 (US1: Full Edit List modal) + Phase 2 (US3: Top-Bar Mode Badges) are both P1 and deliver the highest user impact.
- **Incremental Delivery**: Each phase leaves the repository compiling and all tests green.

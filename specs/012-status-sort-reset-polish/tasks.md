# Tasks: Unified Status Messaging, Explicit Sort/Reverse Feedback, and Reset Action Rename

**Input**: Design documents from `/specs/012-status-sort-reset-polish/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, quickstart.md

**Tests**: Unit and headless rendering tests are included in each user story phase to satisfy Constitution Principle III (100% unit-testable TEA domain/update logic) and Principle V (mandatory `cargo nextest run` gate).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

---

## Phase 1: Foundational (Domain Order Model & Toast Normalization)

**Purpose**: Core domain types and state helpers shared across user stories

- [X] T001 Add `SortMode::reversed_label()` and `ListOrderState` (`GitHubOrder`, `GitHubOrderReversed`, `Sorted`, `Custom` with `label()`, `toggle_reverse()`, and `status_message()`) per `data-model.md` (`SortMode`, `ListOrderState`) in `src/domain/sort.rs` and re-export `ListOrderState` from `src/domain/mod.rs`
- [X] T002 [P] Normalize `Toast::info`, `Toast::success`, and `Toast::error` to strip accidental trailing single periods (preserving `...`) and add `list_orders: HashMap<String, ListOrderState>` plus `active_list_order_state(&self)` per `data-model.md` (`AppState.list_orders`, `Toast`) in `src/app/state.rs`
- [X] T003 [P] Add unit tests for `SortMode::reversed_label()`, `ListOrderState` transitions (`toggle_reverse()`, `label()`, `status_message()`), and `Toast` trailing-period normalization in `src/domain/sort.rs` and `src/app/state.rs`

**Checkpoint**: Foundation ready — user story implementation can now proceed.

---

## Phase 2: User Story 1 - Unified, Modern Status Messaging (Priority: P1)

**Goal**: Route all header status messages (loading/saving, syncing, info, success, error) through one consistent visual formatter with zero `[...]` wrappers and zero trailing periods.

**Independent Test**: Render the header in loading, syncing, info toast, success toast, and error states via `TestBackend` and verify zero `[...]` wrappers, consistent semantic prefixes/styles, and zero trailing periods across all status message call sites.

### Implementation for User Story 1

- [X] T004 [US1] Introduce a single pure `format_status_line` helper in `src/ui/header.rs` and route `mutation_in_flight`, `SyncStatus::Loading`, `state.toast`, and `SyncStatus::Error` through it with semantic glyphs (`●` info, `+`/check success, `x`/cross error, spinner loading) and zero `[...]` wrappers
- [X] T005 [P] [US1] Audit and remove trailing periods and inconsistent phrasing from all `Toast::info`, `Toast::success`, and `Toast::error` call sites in `src/app/update.rs`
- [X] T006 [P] [US1] Audit and remove trailing periods and inconsistent phrasing from all `Toast::info`, `Toast::success`, and `Toast::error` call sites in `src/app/modal_update.rs`
- [X] T007 [US1] Update and expand header rendering tests in `src/ui/header.rs` to assert unified formatting, zero `[...]` wrappers, and semantic styling across saving, syncing, info, success, and error states

**Checkpoint**: User Story 1 is complete and independently verifiable.

---

## Phase 3: User Story 2 - Explicit Active Sort & Reverse Order Feedback (Priority: P1)

**Goal**: Display the active sort/order field and direction at all times in the Repos pane title bar, and report the explicit resulting order in the status message whenever Reverse is toggled.

**Independent Test**: Verify `AppState.list_orders` and the Repos pane title bar show `GitHub Order` by default, update to `Name (A -> Z)` on sort, toggle to `Name (Z -> A)` with status `Sorted by Name (Z -> A)` on Reverse, switch to `Custom` on manual move, and reset to `GitHub Order` on sync/push/reset.

### Implementation for User Story 2

- [X] T008 [US2] Update `apply_sort_to_active_list` in `src/app/modal_update.rs` to record `ListOrderState::Sorted { mode, reversed: false }` in `state.list_orders` and emit unified `Sorted by {label}` toast
- [X] T009 [US2] Update `reverse_active_list_order`, `move_selected_repo`, sync completion, and push completion in `src/app/update.rs` to maintain `state.list_orders` (`toggle_reverse()`, `Custom { reversed: false }`, and clearing back to `GitHubOrder`) and emit explicit reverse feedback (`Sorted by Name (Z -> A)`, `Order: GitHub Order (reversed)`, etc.)
- [X] T010 [P] [US2] Display the persistent active order label (`· {order_label}`) in the Repos pane title bar in `src/ui/repos_pane.rs` for both user Star Lists and virtual views without extra allocations
- [X] T011 [US2] Add unit tests in `src/app/update.rs` and `src/ui/repos_pane.rs` covering default `GitHub Order`, sort + reverse + double-reverse for all 5 sort modes, reverse from default order, manual reorder -> `Custom` -> `Custom (reversed)`, and `< 2` repo no-op

**Checkpoint**: User Story 2 is complete and independently verifiable.

---

## Phase 4: User Story 3 - Rename "Undo" Staged Order to "Reset" with `z` Keybinding (Priority: P2)

**Goal**: Rename the staged-order discard action from "Undo" to **Reset** everywhere and bind it cleanly to `z` with zero collision with Refresh (`r`).

**Independent Test**: Verify `z` (and `Z`) maps to `Action::ResetOrder`, `r` maps to `Action::Refresh`, bottom ribbon shows `[z] Reset`, Help modal documents `z / p` as `Reset staged order / Push order to GitHub.com`, and pressing `z` discards staged order + resets `list_orders` with status `Reset order for "<name>"`.

### Implementation for User Story 3

- [X] T012 [US3] Rename `Action::UndoOrder` -> `Action::ResetOrder` in `src/app/action.rs` and update `undo_active_list_order` -> `reset_active_list_order` in `src/app/update.rs` to clear `staged_orders` + `list_orders` and emit `Reset order for "{name}"`
- [X] T013 [US3] Update normal-mode keybinding in `src/main.rs` from `KeyCode::Char('u')` to `KeyCode::Char('z')` -> `Action::ResetOrder` (preserving `r` -> `Action::Refresh`) and update keymap unit tests in `src/main.rs`
- [X] T014 [P] [US3] Update bottom action ribbon hints from `[u] Undo` to `[z] Reset` and update ribbon tests in `src/ui/detail_pane.rs`
- [X] T015 [P] [US3] Update Help modal keybinding text from `u / p  Undo staged order` to `z / p  Reset staged order` in `src/ui/modal.rs`
- [X] T016 [P] [US3] Update keybinding documentation in `README.md` to reflect `z` -> Reset staged order (removing "Undo")

**Checkpoint**: User Story 3 is complete and independently verifiable.

---

## Phase 5: Polish & Quality Gates

**Purpose**: Verify zero regressions, zero leftover "Undo" references, and all 4 mandatory Constitution quality gates.

- [X] T017 Audit repository with grep to confirm 0 remaining user-facing "Undo" references for staged order and 0 `[...]` header status wrappers or trailing periods in `src/app/` and `src/ui/`
- [X] T018 Run all four mandatory quality gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) and verify 0 warnings and 0 failures

---

## Dependencies & Execution Order

- **Phase 1 (Foundational)**: T001, T002, T003 — must complete before Phase 3 (US2) and Phase 4 (US3).
- **Phase 2 (US1)**: Depends on T002 (`Toast` normalization). T005 and T006 can run in parallel.
- **Phase 3 (US2)**: Depends on T001 and T002. T010 can run in parallel with T008/T009.
- **Phase 4 (US3)**: Depends on T002. T012 -> T013; T014, T015, T016 can run in parallel.
- **Phase 5 (Polish)**: Depends on Phases 2, 3, and 4.

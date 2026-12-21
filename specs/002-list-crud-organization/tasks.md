# Tasks: Star List CRUD and Multi-List Repo Organization

**Input**: Design documents from `specs/002-list-crud-organization/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/graphql-mutations.md`, `quickstart.md`

**Tests**: Deterministic unit tests for all modal transitions, tri-state batch planning,
reconciliation, and GraphQL mutation DTOs are required by Constitution Principle III and FR-009.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Maps to User Stories in `spec.md` (`[US1]`, `[US2]`, `[US3]`, `[US4]`)
- Exact file paths included in every task

---

## Phase 1: Foundational (State, Actions, Effects & GraphQL Mutations)

**Purpose**: Extend pure Elm-style state/action types and GitHub GraphQL mutation methods required
by all Feature 002 user stories.

- [X] T001 [P] Add `ToastKind`, `Toast` (`Toast.kind`, `Toast.message`), `TriState`, `ListCheckbox` (`ListCheckbox.list_id`, `ListCheckbox.list_name`, `ListCheckbox.state`), `ModalState`, and `AppState` fields (`AppState.selected_repo_ids`, `AppState.modal`, `AppState.toast`, `AppState.mutation_in_flight`) per `specs/002-list-crud-organization/data-model.md` in `src/app/state.rs` and re-export in `src/app/mod.rs`
- [X] T002 [P] Add CRUD, modal, multi-select, and batch completion variants to `Action` and `Effect` per `specs/002-list-crud-organization/data-model.md` in `src/app/action.rs`
- [X] T003 [P] Add `CREATE_USER_LIST_MUTATION`, `UPDATE_USER_LIST_MUTATION`, `DELETE_USER_LIST_MUTATION`, and strongly-typed `serde` response DTOs per `specs/002-list-crud-organization/contracts/graphql-mutations.md`, plus deserialization unit tests, in `src/github/queries.rs`
- [X] T004 Implement async `create_user_list`, `update_user_list`, and `delete_user_list` methods on `GitHubClient` (reusing existing `update_user_lists_for_item`) in `src/github/client.rs`

**Checkpoint**: All new state types, actions, effects, and GraphQL client methods compile cleanly.

---

## Phase 2: User Story 1 — Create, Rename, and Delete Star Lists (Priority: P1)

**Goal**: Enable creating (`n`), renaming (`R`), and deleting (`D`) Star Lists from the Lists pane
with inline validation, delete confirmation modal, virtual-view guards, and immediate sidebar
reconciliation.

**Independent Test**: Unit tests verify `OpenCreateListModal`, `OpenRenameListModal`,
`OpenDeleteListModal`, empty-name validation, virtual-view guards (`All Stars`/`Uncategorized`),
and `ListCreated`/`ListRenamed`/`ListDeleted` reconciliation without a TTY or network.

- [X] T005 [US1] Implement pure `update()` handlers for `OpenCreateListModal`, `OpenRenameListModal`, `OpenDeleteListModal`, `ModalChar`, `ModalBackspace`, `ModalConfirm`, `ModalCancel`, `ListCreated`, `ListRenamed`, and `ListDeleted` (including virtual-view guards, trimmed non-empty validation, and removing deleted `list_id` from all `Repository.list_ids`) in `src/app/update.rs`
- [X] T006 [US1] Add unit tests for Star List CRUD modal flows, empty-name rejection, virtual-view guards, and `ListCreated`/`ListRenamed`/`ListDeleted` state reconciliation in `src/app/update.rs`

---

## Phase 3: User Story 2 & User Story 3 — Manage Lists Modal & Batch Multi-Select (Priority: P1/P2)

**Goal**: Enable single-repo (`m`) and multi-repo (`Space` + `m`) Star List assignment with
tri-state checkboxes (`Checked`, `Indeterminate`, `Unchecked`), strictly preserving untouched
memberships per repository.

**Independent Test**: Unit tests verify `ToggleMultiSelect`, `ClearMultiSelect`, sidebar-switch
multi-select clearing, tri-state initialization (`All`/`Some`/`None`), `ModalToggle` cycling,
pure `BatchMembershipPlan` computation (skipping unchanged repos), and `BatchMembershipsCompleted`
reconciliation (including partial mid-batch failure).

- [X] T007 [US2] Implement pure `update()` handlers for `OpenManageListsModal` (single-repo and multi-repo tri-state initialization, zero-lists toast guard), `ModalMoveDown`, `ModalMoveUp`, `ModalToggle`, and `ModalConfirm` computing minimal `(repo_id, final_list_ids)` updates while strictly preserving `Indeterminate` lists in `src/app/update.rs`
- [X] T008 [US3] Implement pure `update()` handlers for `ToggleMultiSelect`, `ClearMultiSelect`, clearing `selected_repo_ids` on sidebar navigation, and `BatchMembershipsCompleted` (applying succeeded updates to `Repository.list_ids` and `StarList.repo_ids`, clearing multi-select on full success, and surfacing partial-failure error toasts) in `src/app/update.rs`
- [X] T009 [US3] Add unit tests covering single-repo assignment, multi-select toggle/clear, tri-state batch planning (preserving untouched lists & skipping unchanged repos), and mid-batch partial failure reconciliation in `src/app/update.rs`

---

## Phase 4: User Story 4 — Modal UI, Toast Notifications & Async Event Loop Integration (Priority: P2)

**Goal**: Render centered modals, multi-select visual markers, and color-coded toast notifications,
and wire modal-aware key routing + sequential fail-fast async mutation execution in `src/main.rs`.

**Independent Test**: Launch `cargo run`, verify Create/Rename/Delete modals, Manage Lists modal
with tri-state checkboxes, multi-select markers, toast feedback, and clean `Esc` cancellation.

- [X] T010 [P] [US4] Add modal border, input, checkbox (`[x]`/`[-]`/`[ ]`), multi-select marker, and toast (`Info`/`Success`/`Error`) styles in `src/ui/theme.rs`
- [X] T011 [P] [US4] Create centered modal overlay renderer for `CreateList`, `RenameList`, `ConfirmDeleteList`, and `ManageLists` in `src/ui/modal.rs` and wire into `src/ui/mod.rs`
- [X] T012 [P] [US3] Render multi-select markers (`[x]`/`[ ]`) on repository rows and show selected count in the Repos pane title when `selected_repo_ids` is non-empty in `src/ui/repos_pane.rs`
- [X] T013 [P] [US4] Render transient `Toast` notifications (`Info`/`Success`/`Error`), `mutation_in_flight` indicator, and updated keybinding hints (`[Space] Select`, `[m] Lists`, `[n/R/D] CRUD`) in `src/ui/detail_pane.rs`
- [X] T014 [US4] Update `src/main.rs` with modal-aware key routing (capturing all keys when `state.modal != ModalState::None`, mapping `n`/`R`/`D`/`m`/`Space`/`Esc` otherwise) and async `Effect` dispatch for `CreateList`, `RenameList`, `DeleteList`, and sequential fail-fast `UpdateRepoMemberships` in `src/main.rs`

---

## Phase 5: Polish & Mandatory Quality Gates

**Purpose**: Verify all four non-negotiable Constitution Principle V quality gates across the entire
codebase.

- [X] T015 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete` and fix any formatting, pedantic lint, test, or unused-dependency issues across `Cargo.toml`, `src/`, and `tests/`

---

## Dependencies & Execution Order

- **Phase 1 (Foundational)**: T001, T002, T003 run in parallel; T004 follows T003.
- **Phase 2 (US1 — Star List CRUD)** and **Phase 3 (US2/US3 — Manage Lists & Batch Multi-Select)**:
  Both extend `src/app/update.rs` sequentially after Phase 1.
- **Phase 4 (US4 — UI & Event Loop)**: T010, T011, T012, T013 run in parallel after Phase 1;
  T014 (`src/main.rs`) integrates all new actions and effects.
- **Phase 5 (Polish & Quality Gates)**: Runs after Phases 1–4 complete.

## Parallel Execution Examples

- **Phase 1**: T001 (`state.rs`), T002 (`action.rs`), T003 (`queries.rs`) in parallel.
- **Phase 4**: T010 (`theme.rs`), T011 (`modal.rs`), T012 (`repos_pane.rs`), T013 (`detail_pane.rs`)
  all in parallel.

## Implementation Strategy

- **Pure Core First**: Complete Phases 1–3 with 100% unit-tested state transitions and GraphQL
  mutations before wiring UI overlays in Phase 4.
- **Zero New Crates**: Reuse the exact Feature 001 dependency set to keep builds fast and binary
  footprint lean.
- **Gate Discipline**: Never mark any phase complete until all four commands in T015 pass cleanly.

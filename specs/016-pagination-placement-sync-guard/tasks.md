# Tasks: Right-Pane Pagination Placement & Sync Mutation Guard

**Input**: Design documents from `specs/016-pagination-placement-sync-guard/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `quickstart.md`

**Organization**: Tasks are grouped by user story so each story can be implemented and verified independently.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (`[US1]`, `[US2]`)

---

## Phase 1: User Story 1 — Right-Pane Pagination in Bottom-Right Border (Priority: P1)

**Goal**: Move the repositories (right) pane pagination indicator from the top-right border to the bottom-right border, dynamically sizing available width against any bottom-left status badges so they never collide.

**Independent Test**: Render `repos_pane` with multiple pages (with and without bottom-left badges, at wide and narrow widths) and verify the top border contains only the left-aligned title/count while the bottom-right border displays the pagination indicator without overlapping bottom-left badges.

- [x] T001 [P] [US1] Move right-pane pagination indicator from `title_top` to `title_bottom` right-aligned and compute `available_right` by subtracting bottom-left badge width and border padding in `src/ui/repos_pane.rs`
- [x] T002 [US1] Update existing repos-pane border tests and add narrow-width badge + bottom-right pagination non-overlap tests in `src/ui/repos_pane.rs`

**Checkpoint**: User Story 1 is independently complete and verifiable via `cargo nextest run repos_pane`.

---

## Phase 2: User Story 2 — Block All Mutations & Mutation Prompts While Sync Is Running (Priority: P1)

**Goal**: Block all mutating actions and mutation modal confirmations while `SyncStatus::Loading` is active (showing a brief informational toast), replace empty-state mutation prompts in the Lists pane with a syncing placeholder, and hide mutation hints in the bottom keybinding ribbon while syncing.

**Independent Test**: Set `state.sync_status = SyncStatus::Loading` and verify: (1) all blocked mutation actions open no modal, mutate no reorder state, emit zero effects, and set the sync-guard info toast; (2) read-only actions still work; (3) `lists_pane` renders `"Syncing Star Lists..."` instead of `"No lists yet. Press 'n' to create one."`; (4) `detail_pane` renders `RibbonContext::Syncing` with no mutation hints.

- [x] T003 [P] [US2] Add `AppState::is_first_load_syncing()` in `src/app/state.rs` and pure sync mutation guard helper (`SyncStatus::Loading` per `data-model.md` `SyncStatus` & `Toast`) in `src/app/update.rs`, applying it to `OpenCreateListModal`, `OpenEditListModal`, `OpenDeleteListModal`, `OpenManageListsModal`, `OpenSortPicker`, `OpenPushConfirm`, `ReverseOrder`, `MoveRepoDown`, `MoveRepoUp`, `ResetOrder`, and mutating `ModalConfirm` branches
- [x] T004 [P] [US2] Keep background panes quiet/blank during first-load sync (`is_first_load_syncing()`): suppress empty-state and duplicated `"Syncing..."` text in `src/ui/lists_pane.rs`, `src/ui/repos_pane.rs`, and `src/ui/detail_pane.rs`, and render a centered Sync modal overlay using the shared generic modal frame in `src/ui/modal/mod.rs` (wired from `src/ui/mod.rs`)
- [x] T005 [P] [US2] Add `RibbonContext::Syncing` (per `data-model.md` `RibbonContext`) checked first in `RibbonContext::from_state` with read-only `SYNCING_ITEMS` (navigation, pane focus, quit, trailing `[?] Help`) in `src/ui/detail_pane.rs`
- [x] T006 [US2] Add unit tests covering all blocked mutation actions, informational toast, read-only action passthrough (`q` / `Ctrl+C` / navigation), and post-sync recovery during/after `SyncStatus::Loading` in `src/app/update.rs`
- [x] T007 [P] [US2] Add unit tests for first-load centered Sync modal + quiet/blank background panes vs manual refresh (no modal, header-only sync status) in `src/ui/mod.rs`, `src/ui/lists_pane.rs`, and `src/ui/repos_pane.rs`
- [x] T008 [P] [US2] Add unit tests for `RibbonContext::Syncing` priority and rendered ribbon output (zero mutation hints, preserves `[?] Help` and `[q] Quit`) in `src/ui/detail_pane.rs`

**Checkpoint**: User Story 2 is independently complete and verifiable via `cargo nextest run`.

---

## Phase 3: Polish & Mandatory Quality Gates

**Purpose**: Verify full suite compliance with Constitution Principle V.

- [x] T009 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete` from repository root and resolve any findings

---

## Dependencies & Execution Order

- **User Story 1 (T001–T002)** and **User Story 2 (T003–T008)** touch disjoint files (`repos_pane.rs` vs `update.rs`, `lists_pane.rs`, `detail_pane.rs`) and can be implemented in parallel or sequentially.
- Within US1: `T001` → `T002`.
- Within US2: `T003`, `T004`, `T005` can run in parallel; then `T006`, `T007`, `T008` verify each module.
- **Phase 3 (T009)** runs after all US1 and US2 tasks complete.

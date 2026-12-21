# Tasks: Sorting and Reordering Star Lists on GitHub.com

**Input**: Design documents from `specs/003-sort-reorder-push/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `quickstart.md`

**Tests**: Deterministic unit tests for all 5 sort modes, manual swap, O(N) minimal-diff planner
(with simulation round-trip checks), modal flows, and failure recovery are required by Constitution
Principle III and FR-004.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Maps to User Stories in `spec.md` (`[US1]`, `[US2]`, `[US3]`, `[US4]`)
- Exact file paths included in every task

---

## Phase 1: Foundational — Pure Sorting & Minimal-Diff Reorder Planner (US2 Core)

**Purpose**: Build and heavily unit-test the pure sorting, manual reorder, and O(N) minimal-diff
planner in `src/domain/sort.rs` before wiring any TUI or network code.

- [ ] T001 [US2] Define `SortMode` (`Stars`, `Updated`, `Name`, `Language`, `StarredAt`), `ReorderPlan` (`ReorderPlan.list_id`, `ReorderPlan.moves`, `ReorderPlan.total_api_calls`), `sort_repo_ids()`, `swap_adjacent()`, and O(N) `plan_minimal_reorder()` (FIFO append-to-end longest-prefix-subsequence) per `specs/003-sort-reorder-push/data-model.md` in `src/domain/sort.rs` and export in `src/domain/mod.rs`
- [ ] T002 [US2] Add comprehensive deterministic unit tests in `src/domain/sort.rs` covering all 5 `SortMode` variants (including `None` language last + tie-breakers), empty/single-item lists, already-sorted lists (0 moves), single-item move to back (1 move), full reversal, and simulation round-trip verification across arbitrary permutations

**Checkpoint**: `src/domain/sort.rs` is 100% pure and unit-tested without TTY or network.

---

## Phase 2: Application State, Actions & Pure Staging / Push / Quit Transitions (US1 & US4)

**Purpose**: Extend `AppState`, `Action`, `Effect`, and pure `update()` to support in-memory
staging (`staged_orders`), dirty detection, Undo (`u`), Sort Picker (`s`), Confirm Push (`P`),
progress streaming, failure recovery, and Confirm Quit (`q`).

- [ ] T003 [P] Add `PushProgress` (`PushProgress.list_id`, `PushProgress.list_name`, `PushProgress.completed`, `PushProgress.total`, `PushProgress.current_repo`), new `ModalState` variants (`SortPicker`, `ConfirmPush`, `PushInProgress`, `ConfirmQuit`), and `AppState.staged_orders` + dirty helper methods (`is_list_dirty`, `has_dirty_orders`, `active_list_order`) per `specs/003-sort-reorder-push/data-model.md` in `src/app/state.rs` and re-export in `src/app/mod.rs`
- [ ] T004 [P] Add `OpenSortPicker`, `ReverseOrder`, `MoveRepoDown`, `MoveRepoUp`, `UndoOrder`, `OpenPushConfirm`, `PushProgressUpdate`, `PushCompleted`, and `Effect::PushListOrder` per `specs/003-sort-reorder-push/data-model.md` in `src/app/action.rs`
- [ ] T005 [US1] Implement pure `update()` handlers for `OpenSortPicker`, `SortPicker` navigation/confirm, `ReverseOrder`, `MoveRepoDown`, `MoveRepoUp`, and `UndoOrder` (including virtual-view guards and auto-clearing `staged_orders` when order matches synced GitHub order) in `src/app/update.rs`
- [ ] T006 [US3] Implement pure `update()` handlers for `OpenPushConfirm` (using `plan_minimal_reorder` and clean-list guard), `ConfirmPush` confirm (emitting `Effect::PushListOrder` with preserved `other_list_ids` and `250ms` pacing), `PushProgressUpdate`, and `PushCompleted` (reconciling refreshed list order, clearing `staged_orders`, reporting success or mid-push failure toast) in `src/app/update.rs`
- [ ] T007 [US4] Implement unsaved-order Quit guard in `update()` (opening `ModalState::ConfirmQuit` when `has_dirty_orders()` is true, exiting immediately when clean) and clean up stale `staged_orders` on `ListDeleted` / `BatchMembershipsCompleted` in `src/app/update.rs`
- [ ] T008 [US1] Add deterministic unit tests in `src/app/update.rs` covering sort staging, reverse auto-clean, manual `J`/`K` movement + cursor tracking, Undo (`u`), virtual-view guards, `ConfirmPush` planning, mid-push failure reconciliation, and dirty Quit guard

---

## Phase 3: Paced Sequential GitHub Executor & Targeted List Re-Fetch (US3 & US4)

**Purpose**: Execute `Effect::PushListOrder` safely against GitHub.com with `250ms` pacing, strict
preservation of other Star Lists, live progress streaming, and fast targeted single-list re-fetch.

- [ ] T009 [P] [US3] Add `fetch_single_list_items(&self, list_id: &str) -> Result<(Vec<String>, Option<RateLimit>), GitHubError>` using `FETCH_LIST_ITEMS_QUERY` on `GitHubClient` in `src/github/client.rs`
- [ ] T010 [US3] Create paced sequential executor `execute_reorder_push` in `src/github/sync_order.rs` (exported in `src/github/mod.rs`) that removes & re-adds each planned repo with `delay_ms` pacing while strictly preserving all other Star Lists, streams `PushProgress` via `mpsc`, halts immediately on error, and calls `fetch_single_list_items` to return truthful post-push state

---

## Phase 4: TUI Indicators, Modals, Progress Bar & Keybindings (US1, US3 & US4)

**Purpose**: Render dirty indicators, Sort Picker, Confirm Push, live `Gauge` progress bar, Confirm
Quit modal, and wire keybindings (`s`, `S`, `J`, `K`, `u`, `P`) in `src/main.rs`.

- [ ] T011 [P] [US1] Render dirty `*` indicator next to modified Star Lists in `src/ui/lists_pane.rs`
- [ ] T012 [P] [US1] Render `*unsaved order` indicator in the Repos pane title when the active Star List is dirty in `src/ui/repos_pane.rs`
- [ ] T013 [P] [US3] Render `SortPicker`, `ConfirmPush` (showing moves, `2 * moves` API calls, remaining rate limit + warning), `PushInProgress` (with `ratatui::widgets::Gauge` progress bar), and `ConfirmQuit` modals in `src/ui/modal.rs`
- [ ] T014 [P] [US1] Update footer keybinding hints (`[s] Sort [J/K] Move [P] Push [u] Undo`) in `src/ui/detail_pane.rs`
- [ ] T015 [US3] Wire keybindings (`s`, `S`, `J`, `K`, `u`, `P`), modal routing for `SortPicker`/`ConfirmPush`/`PushInProgress`/`ConfirmQuit`, and `Effect::PushListOrder` async dispatch in `src/main.rs`

---

## Phase 5: Polish & Mandatory Quality Gates

**Purpose**: Verify all four non-negotiable Constitution Principle V quality gates across the entire
codebase.

- [ ] T016 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete` and fix any formatting, pedantic lint, test, or unused-dependency issues across `Cargo.toml`, `src/`, and `tests/`

---

## Dependencies & Execution Order

- **Phase 1 (T001–T002)**: Independent pure domain core; blocks Phase 2.
- **Phase 2 (T003–T008)**: T003 & T004 run in parallel; T005–T008 extend `src/app/update.rs`.
- **Phase 3 (T009–T010)** and **Phase 4 UI (T011–T014)**: Can run in parallel after Phase 2;
  T015 (`src/main.rs`) integrates everything.
- **Phase 5 (T016)**: Final quality gate pass.

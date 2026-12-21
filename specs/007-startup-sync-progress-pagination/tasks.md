# Tasks: Engaging Startup Sync Progress and Dynamic Pane Pagination

**Input**: Design documents from `specs/007-startup-sync-progress-pagination/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `quickstart.md`

**Organization**: Tasks are grouped by user story (US1, US2, US3) so each story can be implemented and verified independently.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: Maps to user stories in `spec.md` (`[US1]`, `[US2]`, `[US3]`)
- Exact file paths included in every task

---

## Phase 1: Foundational (Pure Domain & State Types)

**Purpose**: Establish pure, panic-free data types and pagination math shared across user stories.

- [X] T001 [P] Add `SyncPhase` and `SyncProgress` (citing `data-model.md`: `SyncProgress.phase`, `SyncProgress.lists_loaded`, `SyncProgress.lists_total`, `SyncProgress.repos_loaded`, `SyncProgress.repos_total`) plus `SyncProgress::format_summary()` in `src/domain/models.rs` and re-export from `src/domain/mod.rs`
- [X] T002 [P] Create pure `PaginationInfo` (`data-model.md`: `PaginationInfo.current_page`, `PaginationInfo.total_pages`, `PaginationInfo.page_size`, `PaginationInfo.range_start`, `PaginationInfo.range_end`, `PaginationInfo.total_items`), `compute_pagination(total_items, selected_index, visible_rows)`, and `format_page_indicator(info, max_width)` in `src/domain/pagination.rs` and export from `src/domain/mod.rs`
- [X] T003 [P] Add unit tests for `compute_pagination` and `format_page_indicator` (0 items, single page, multi-page, `visible_rows == 0`, narrow border abbreviation, large counts) in `src/domain/pagination.rs`
- [X] T004 Extend `AppState` with `sync_progress`, `spinner_frame`, `has_synced_once`, `lists_page_size`, and `repos_page_size` (citing `data-model.md`: `AppState.sync_progress`, `AppState.spinner_frame`, `AppState.has_synced_once`, `AppState.lists_page_size`, `AppState.repos_page_size`) and `SPINNER_FRAMES` helper in `src/app/state.rs`
- [X] T005 Add `Action::Tick`, `Action::SyncProgress(SyncProgress)`, `Action::ViewportResized { lists_page_size, repos_page_size }`, `Action::PageDown`, and `Action::PageUp` (citing `data-model.md` `Action` additions) in `src/app/action.rs`

**Checkpoint**: Pure domain types, pagination math, and `AppState`/`Action` extensions compile cleanly with `cargo nextest run`.

---

## Phase 2: User Story 1 — Immediate Launch with Live Sync Progress (Priority: P1)  MVP

**Goal**: Render the TUI immediately on launch with an animating Braille spinner and incremental live sync progress counts during initial sync and manual refresh, while allowing immediate clean exit (`q`/`Ctrl+C`).

**Independent Test**: Launch or simulate multi-page sync; verify first frame renders before sync finishes, spinner advances on `Action::Tick`, live counts update on `Action::SyncProgress`, initial sync shows loading state in Repos pane, manual refresh preserves existing data, and `q`/`Ctrl+C` exits immediately.

- [X] T006 [US1] Implement pure `update()` handlers for `Action::Tick` (advance `spinner_frame` while `SyncStatus::Loading`), `Action::SyncProgress`, `Action::Refresh` (reset `sync_progress`), `Action::SyncSucceeded` (set `has_synced_once = true`, clear `sync_progress`), and `Action::SyncFailed` (clear `sync_progress`) in `src/app/update.rs`
- [X] T007 [US1] Implement `GitHubClient::fetch_all_with_progress` emitting incremental `SyncProgress` updates as Star Lists and starred repository pages are fetched (keeping `fetch_all()` as a thin wrapper) in `src/github/client.rs`
- [X] T008 [P] [US1] Update top header center zone to render the animated Braille spinner frame and `SyncProgress::format_summary()` during `SyncStatus::Loading` (both initial sync and manual refresh) in `src/ui/header.rs`
- [X] T009 [P] [US1] Update Repos pane empty/loading state to show a dedicated centered loading view with animated spinner and live progress summary when `sync_status == SyncStatus::Loading && !state.has_synced_once`, while keeping existing repos visible during manual refresh (`has_synced_once == true`) in `src/ui/repos_pane.rs`
- [X] T010 [US1] Update startup and event loop in `src/main.rs` to draw the first TUI frame immediately before awaiting sync, wire `Effect::FetchAll` to `fetch_all_with_progress` forwarding `Action::SyncProgress`, drive `Action::Tick` on a 100ms interval while loading, and ensure `q`/`Ctrl+C` exits cleanly during active sync
- [X] T011 [US1] Add unit and `TestBackend` tests for `Action::Tick`, `Action::SyncProgress`, header spinner/progress rendering, and initial-vs-refresh Repos pane rendering in `src/app/update.rs`, `src/ui/header.rs`, and `src/ui/repos_pane.rs`

**Checkpoint**: User Story 1 is fully functional and independently testable.

---

## Phase 3: User Story 2 — Dynamic Pagination & Border Indicators for Lists and Repos Panes (Priority: P2)

**Goal**: Compute dynamic pagination from each pane's actual visible inner row height and total item count, render clean right-aligned page/range indicators in both pane borders, and recalculate immediately on terminal resize or filter/list changes.

**Independent Test**: Render Lists and Repos panes across `60x16`, `80x24`, and `140x40` viewports with 0, single-page, and multi-page item counts; verify exact `Page X/Y · A-B of N` indicators, narrow-width abbreviation, and dynamic recalculation on resize.

- [X] T012 [US2] Add pure `compute_pane_page_sizes(terminal_height: u16) -> (usize, usize)` helper matching the exact layout geometry (1 header + 6 bottom + 4 Views + borders/table header, each `.max(1)`) in `src/ui/mod.rs`
- [X] T013 [US2] Implement `Action::ViewportResized { lists_page_size, repos_page_size }` handler in `src/app/update.rs` and dispatch it on startup and on `Event::Resize` in `src/main.rs`
- [X] T014 [P] [US2] Update `src/ui/lists_pane.rs` to compute `PaginationInfo` from `chunks[1]` inner height (`height.saturating_sub(2).max(1)`), slice rendered `ListItem`s to the active page window (zero off-screen allocations), and render `format_page_indicator` as a right-aligned top border title
- [X] T015 [P] [US2] Update `src/ui/repos_pane.rs` to compute `PaginationInfo` from `area` inner table body height (`height.saturating_sub(3).max(1)`), slice rendered `Row`s to the active page window (zero off-screen allocations, zero unnecessary `.clone()`), and render `format_page_indicator` as a right-aligned top border title
- [X] T016 [US2] Add `TestBackend` tests verifying border page indicators, single-page concise formatting, zero-item omission, narrow-width abbreviation, and resize recalculation in `src/ui/lists_pane.rs` and `src/ui/repos_pane.rs`

**Checkpoint**: User Story 2 is fully functional and independently testable.

---

## Phase 4: User Story 3 — Page-Jump Navigation (`PgUp` / `PgDn`) (Priority: P3)

**Goal**: Allow rapid full-page vertical navigation in whichever pane is focused (`Lists` or `Repos`) using `PgUp` and `PgDn` in normal mode, with clean clamping at bounds and documentation in the Help modal.

**Independent Test**: Press `PgDn` and `PgUp` in both focused panes with multi-page data; verify selection jumps by exact visible page size, clamps cleanly at first/last item, and is ignored while a modal or filter input is active.

- [X] T017 [US3] Implement pure `Action::PageDown` and `Action::PageUp` handlers in `src/app/update.rs` using `state.lists_page_size` (when `PaneFocus::Lists`) and `state.repos_page_size` (when `PaneFocus::Repos`), clamping cleanly to valid bounds and resetting/clamping `selected_repo` when sidebar selection changes
- [X] T018 [US3] Map `KeyCode::PageDown` -> `Action::PageDown` and `KeyCode::PageUp` -> `Action::PageUp` in normal mode (not in modals or filter editing) in `src/main.rs`
- [X] T019 [P] [US3] Document `PgUp / PgDn` page-jump navigation in the Help modal in `src/ui/modal.rs`
- [X] T020 [US3] Add unit tests for `Action::PageDown` and `Action::PageUp` across both panes, including boundary clamping, empty lists, and Views-to-Lists transitions in `src/app/update.rs`

**Checkpoint**: All three user stories are complete and independently testable.

---

## Phase 5: Polish & Mandatory Quality Gates

**Purpose**: Verify full compliance with `gh-starry` Constitution Principle V and quickstart scenarios.

- [X] T021 Run all four mandatory quality gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) and resolve any findings

---

## Dependencies & Execution Order

- **Phase 1 (Foundational)**: T001, T002, T003 can run in parallel; T004 and T005 follow T001.
- **Phase 2 (US1 — MVP)**: Depends on Phase 1 (T001, T004, T005). T008 and T009 can run in parallel.
- **Phase 3 (US2)**: Depends on Phase 1 (T002, T004, T005). T014 and T015 can run in parallel.
- **Phase 4 (US3)**: Depends on Phase 3 (T012, T013) for dynamic page sizes. T019 can run in parallel.
- **Phase 5 (Polish)**: Depends on Phases 2–4.

## Implementation Strategy

- **MVP First**: Complete Phase 1 + Phase 2 (US1) for immediate startup TUI + animated live sync progress.
- **Incremental Delivery**: Add Phase 3 (US2 dynamic pagination & border indicators), then Phase 4 (US3 `PgUp`/`PgDn`), finishing with Phase 5 quality gates.

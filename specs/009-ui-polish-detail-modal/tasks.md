# Tasks: UI Alignment Fixes, Resize Clamping, Sync Loader Deduplication, and Redesigned Repo Detail Modal

**Input**: Design documents from `specs/009-ui-polish-detail-modal/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `quickstart.md`

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: Maps task to user story (`US1`, `US2`, `US3`, `US4`)
- Every task includes exact repository-relative file paths.

---

## Phase 1: Foundational State & Helpers

**Purpose**: Shared `AppState` fields and action variants needed across user stories.

- [X] T001 Add `AppState.terminal_width`, `AppState.terminal_height`, and `AppState.detail_modal_size_pct` (with `DEFAULT_DETAIL_MODAL_PCT`, `MIN_DETAIL_MODAL_PCT`, `MAX_DETAIL_MODAL_PCT`, `DETAIL_MODAL_STEP_PCT` per `data-model.md`) in `src/app/state.rs`
- [X] T002 [P] Add `Action::ResizeModalGrow`, `Action::ResizeModalShrink`, and `Action::ResizeModalReset` variants in `src/app/action.rs`
- [X] T003 Initialize `AppState.terminal_width` and `AppState.terminal_height` from initial terminal dimensions and keep them updated on `Event::Resize` in `src/main.rs`

**Checkpoint**: Foundational state and action definitions compile cleanly.

---

## Phase 2: User Story 1 - Immediate Split-Pane Resize Response at Bounds (Priority: P1)

**Goal**: Clamp stored `AppState.sidebar_width_pct` directly to the exact effective visual min/max bounds for `AppState.terminal_width` so `[` and `]` respond on the very first keypress in both directions.

**Independent Test**: Repeatedly dispatch `ResizeSidebarGrow` (10x) then 1x `ResizeSidebarShrink` (and reverse) across terminal widths 80, 120, 160, and 240; verify `compute_sidebar_width` changes immediately on the first reverse keypress.

- [X] T004 [US1] Implement `effective_sidebar_pct_bounds(total_width: u16) -> (u16, u16)` in `src/ui/mod.rs` derived from `MIN_SIDEBAR_COLS`, `MAX_SIDEBAR_COLS`, and `MIN_REPOS_COLS`
- [X] T005 [US1] Update `Action::ResizeSidebarGrow`, `Action::ResizeSidebarShrink`, and `Action::Resize` handlers in `src/app/update.rs` to clamp `AppState.sidebar_width_pct` (per `data-model.md`) to `effective_sidebar_pct_bounds(state.terminal_width)`
- [X] T006 [US1] Add unit tests for `effective_sidebar_pct_bounds` and immediate first-keypress reversal at narrow, standard, and wide terminal widths in `src/ui/mod.rs` and `src/app/update.rs`

**Checkpoint**: User Story 1 is independently functional and unit-tested.

---

## Phase 3: User Story 2 - Stable Sidebar Alignment and Smooth Views/Lists Switching (Priority: P1)

**Goal**: Reserve a fixed 2-character leading gutter on every row in both Views and Lists panes so text never shifts horizontally on focus change, while preserving seamless `Up`/`Down` and `Tab`/`Shift+Tab` switching.

**Independent Test**: Render `lists_pane::render` into `TestBackend` with focus on Views, Lists, and Repos; assert item text starts at the exact same horizontal column across all focus states and boundary navigation works cleanly.

- [X] T007 [P] [US2] Add `.highlight_spacing(HighlightSpacing::Always)` (fixed 2-character leading gutter) to both Views and Lists `List` widgets in `src/ui/lists_pane.rs`
- [X] T008 [US2] Verify and add `TestBackend` alignment and Views/Lists boundary-traversal tests (including empty Lists pane edge case) in `src/ui/lists_pane.rs` and `src/app/update.rs`

**Checkpoint**: User Story 2 is independently functional and verified with headless render tests.

---

## Phase 4: User Story 3 - Deduplicated Startup and Background Sync Indicators (Priority: P2)

**Goal**: Show sync progress only in the centered main repository pane during initial boot (`!AppState.has_synced_once`) and only in the top header bar during subsequent background refreshes (`AppState.has_synced_once`).

**Independent Test**: Render `header::render` and `repos_pane::render` under initial loading (`has_synced_once = false`), background refresh (`has_synced_once = true`), and completed empty state; verify sync text appears in at most one region at any time.

- [X] T009 [P] [US3] Gate the top header bar sync spinner/progress on `state.sync_status == SyncStatus::Loading && state.has_synced_once` (per `data-model.md` `AppState.has_synced_once`) in `src/ui/header.rs`
- [X] T010 [US3] Add `TestBackend` tests verifying no duplicate sync indicator on initial boot, header-only spinner on background refresh, and clean empty/error states in `src/ui/header.rs` and `src/ui/repos_pane.rs`

**Checkpoint**: User Story 3 is independently functional and verified.

---

## Phase 5: User Story 4 - Compact Bottom Detail Bar and Redesigned Resizable Repo Detail Modal (Priority: P2)

**Goal**: Make the bottom detail bar single-line with Unicode-safe `...` truncation, and redesign the Repo Detail modal (`Enter` / `i`) with styled metadata badges, scrollable wrapped description, and proportional keyboard resizing (`+`/`=`, `-`, `0`) remembered for the session.

**Independent Test**: Render `detail_pane::render` with long Unicode descriptions (single-line `...` truncation), and render `ModalState::RepoDetail` with badges, vertical scrolling, and `+`/`-`/`0` resize actions persisted across close/reopen.

- [X] T011 [P] [US4] Implement Unicode-safe `truncate_single_line` and replace multi-line wrapping in the bottom detail bar in `src/ui/detail_pane.rs`
- [X] T012 [P] [US4] Add styled badge helper styles (stars, language, topics, Star List memberships) in `src/ui/theme.rs`
- [X] T013 [US4] Map `+`/`=`, `-`, and `0` to `Action::ResizeModalGrow`, `Action::ResizeModalShrink`, and `Action::ResizeModalReset` when `ModalState::RepoDetail` is active in `src/main.rs`
- [X] T014 [US4] Handle `Action::ResizeModalGrow`, `Action::ResizeModalShrink`, and `Action::ResizeModalReset` in `src/app/update.rs` updating `AppState.detail_modal_size_pct` (per `data-model.md`) within `[MIN_DETAIL_MODAL_PCT, MAX_DETAIL_MODAL_PCT]` and keeping `ModalState::RepoDetail.scroll` safe
- [X] T015 [US4] Redesign `render_repo_detail` and add `compute_modal_rect` in `src/ui/modal.rs` with clean visual hierarchy, styled metadata badges (omitting empty ones), full word-wrapped description, clamped vertical scrolling with scroll indicator, proportional sizing from `AppState.detail_modal_size_pct`, and updated keybinding footer
- [X] T016 [US4] Add unit and `TestBackend` tests for single-line Unicode truncation, modal badge rendering, missing-metadata edge cases, scroll clamping, and proportional `+`/`-`/`0` resize with session persistence in `src/ui/detail_pane.rs`, `src/ui/modal.rs`, and `src/app/update.rs`

**Checkpoint**: User Story 4 is independently functional and verified.

---

## Phase 6: Polish & Mandatory Quality Gates

**Purpose**: Final cross-cutting verification against Constitution Principle V.

- [X] T017 Verify zero unnecessary `.clone()` in modified `view()` paths and run all four mandatory quality gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) across the workspace

---

## Dependencies & Execution Order

- **Phase 1 (Foundational)**: T001–T003 must complete before US1 (T005) and US4 (T013–T015).
- **US1 (Phase 2)**, **US2 (Phase 3)**, **US3 (Phase 4)**, and **US4 (Phase 5)** are independent of one another and can be implemented in priority order (`US1 -> US2 -> US3 -> US4`) or in parallel where file paths do not overlap (`T007`, `T009`, `T011`, `T012`).
- **Phase 6 (Polish)**: Runs after all user stories are complete.

## Implementation Strategy

- **MVP Scope**: Phase 1 + Phase 2 (US1: Split-pane resize clamping) + Phase 3 (US2: Sidebar alignment).
- **Incremental Delivery**: Add US3 (Sync loader deduplication) and US4 (Compact bottom bar + Redesigned Resizable Repo Detail modal), finishing with all four Constitution Principle V quality gates.

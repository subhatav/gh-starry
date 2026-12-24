# Tasks: Repo Details Pane Resizing, Restored Modal Topics, and Generic Modal Behavior

**Input**: Design documents from `specs/015-details-pane-generic-modals/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `quickstart.md`

**Organization**: Tasks are grouped by user story so each story can be implemented and verified independently.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: Maps to User Stories in `spec.md` (`[US1]`, `[US2]`, `[US3]`)

---

## Phase 1: Foundational (State & Action Refactor)

**Purpose**: Replace bespoke modal resize state/actions with bottom Repo Details Pane resize state/actions so all user stories build on a clean TEA foundation.

- [X] T001 Replace `repo_detail_width_pct` / `repo_detail_height_pct` and their `*_REPO_DETAIL_*_PCT` constants with `AppState.detail_pane_height` and `DEFAULT_DETAIL_PANE_HEIGHT` / `MIN_DETAIL_PANE_HEIGHT` / `DETAIL_PANE_RESIZE_STEP` (per `data-model.md` `AppState.detail_pane_height`) in `src/app/state.rs`
- [X] T002 [P] Replace `ResizeModalWiden`, `ResizeModalNarrow`, `ResizeModalGrowHeight`, `ResizeModalShrinkHeight`, and `ResizeModalReset` with `ResizeDetailPaneShrink`, `ResizeDetailPaneGrow`, and `ResetPaneSizes` in `src/app/action.rs`
- [X] T003 Simplify `ModalState::RepoDetail` to `RepoDetail { scroll: u16 }` (per `data-model.md` `ModalState::RepoDetail`) in `src/app/state.rs` and `src/app/modal_update.rs`

**Checkpoint**: State and actions compile cleanly once callers are updated in Phases 2–4.

---

## Phase 2: User Story 1 — Resize Bottom Repo Details Pane & Show Non-Redundant Details (Priority: P1)  MVP

**Goal**: Make the bottom Repo Details Pane display only Star List memberships and the full wrapped description, and allow resizing it vertically with `{` / `}` and resetting with `|`.

**Independent Test**: Unit tests in `src/app/update.rs` and `TestBackend` rendering tests in `src/ui/detail_pane.rs` and `src/ui/mod.rs` verify `{`/`}`/`|` height stepping, clamping on small terminals, updated page-size calculation, wrapped multi-line description rendering, and absence of redundant metadata.

- [X] T004 [US1] Add pure `compute_detail_pane_height(terminal_height, requested)` helper, update `compute_pane_page_sizes(terminal_height, detail_pane_height)`, and wire dynamic bottom pane height into `render()` in `src/ui/mod.rs`
- [X] T005 [US1] Handle `ResizeDetailPaneShrink`, `ResizeDetailPaneGrow`, and `ResetPaneSizes` (resetting both `sidebar_width_pct` and `detail_pane_height` to their defaults) in `src/app/update.rs` (clamping against current terminal height) and pass `state.detail_pane_height` into `compute_pane_page_sizes`
- [X] T006 [US1] Wire `{` -> `ResizeDetailPaneShrink`, `}` -> `ResizeDetailPaneGrow`, and `|` -> `ResetPaneSizes` in normal workspace mode and remove modal resize keybindings in `src/input.rs`
- [X] T007 [US1] Update `render()` in `src/ui/detail_pane.rs` to allocate `Constraint::Min(0)` for the detail pane + `Constraint::Length(1)` for the ribbon, display only `Lists:` memberships and full wrapped description (`Wrap { trim: true }`), and omit topics/stars/language/URL/updated date
- [X] T008 [US1] Add/update unit tests for bottom Repo Details Pane resize stepping, clamping, reset, and wrapped non-redundant rendering in `src/app/update.rs` and `src/ui/detail_pane.rs`

**Checkpoint**: User Story 1 is independently functional and verifiable via `cargo nextest run`.

---

## Phase 3: User Story 2 — Restore Topics & Simplify Repo Details Modal (Priority: P1)

**Goal**: Restore GitHub topics in the Repo Details Modal (omitting the section when empty), include complete repo metadata, and remove manual modal resizing logic and hints.

**Independent Test**: Rendering tests in `src/ui/modal/details.rs` and `src/ui/modal/mod.rs` verify topics appear when present, are omitted when empty, long content scrolls cleanly, and no modal resize hints or bespoke sizing math remain.

- [X] T009 [US2] Restore the `Topics:` line (styled with `theme::badge_topic()`, omitted when `repo.topics.is_empty()`) and ensure complete repo metadata (stars, language, updated date, URL, lists, topics, full description) in `build_repo_detail_lines()` in `src/ui/modal/details.rs`
- [X] T010 [US2] Remove `compute_detail_modal_rect()` and modal resize hints (`[/], -/+, 0` and `{width}%×{height}%`) from `render_repo_detail()` in `src/ui/modal/details.rs`
- [X] T011 [US2] Add/update unit tests verifying restored topics (present and empty cases), full metadata, scrolling, and absence of modal resize hints in `src/ui/modal/details.rs` and `src/ui/modal/mod.rs`

**Checkpoint**: User Story 2 is independently functional and verifiable via `cargo nextest run`.

---

## Phase 4: User Story 3 — Unified Generic Modal Behavior & Help Updates (Priority: P2)

**Goal**: Drive standard modals through a single generic modal renderer (centering, content-aware sizing, terminal clamping, rounded border, scroll indicator, optional pinned footer) and update Help modal keybinding documentation.

**Independent Test**: Rendering tests across standard modals (`RepoDetail`, `ListDetail`, `Help`, confirmation modals) at normal (`100x30`) and small (`40x12`) terminal sizes verify consistent framing, clamping, scrolling, and accurate Help keybinding entries.

- [X] T012 [US3] Implement shared `render_scrollable_modal()` helper (centered `compute_paragraph_modal_dims`, `Clear`, rounded `Block`, right-aligned scroll indicator, optional pinned footer, wrapped `Paragraph`) in `src/ui/modal/mod.rs`
- [X] T013 [P] [US3] Migrate `render_repo_detail()` and `render_list_detail()` to use `render_scrollable_modal()` in `src/ui/modal/details.rs`
- [X] T014 [P] [US3] Migrate `render_help()` to use `render_scrollable_modal()` and update keybinding entries to document `{ / }` (resize details pane) and `|` (`Reset layout`, alongside `z` as `Reset order`), removing old modal resize entries in `src/ui/modal/help.rs`
- [X] T015 [US3] Migrate confirmation/status modals (`ConfirmDeleteList`, `ConfirmPush`, `ConfirmQuit`, `PushInProgress`) to use the shared generic modal helper and add small-terminal (`40x12`) clamping tests in `src/ui/modal/mod.rs`

**Checkpoint**: All user stories are complete and independently verified.

---

## Phase 5: Polish & Mandatory Quality Gates

**Purpose**: Verify formatting, strict lints, full test suite, and dependency hygiene per Constitution Principle V.

- [X] T016 Run all four mandatory quality gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) and fix any issues

---

## Dependencies & Execution Order

- **Phase 1 (Foundational)**: T001–T003 first.
- **Phase 2 (US1)**: Depends on Phase 1 (T004 → T005 → T006/T007 → T008).
- **Phase 3 (US2)**: Depends on Phase 1 (T009 → T010 → T011). Can proceed in parallel with Phase 2 if desired.
- **Phase 4 (US3)**: T012 first, then T013 and T014 in parallel, then T015.
- **Phase 5 (Polish)**: Runs after Phases 2–4 complete.

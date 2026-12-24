# Tasks: First-Class Mouse Support with Keyboard-First Ergonomics

**Input**: Design documents from `specs/019-mouse-support/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `quickstart.md`  
**Tests**: Pure deterministic unit tests included (per Constitution III & V and FR-009/SC-005).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: User story label (`[US1]`, `[US2]`, `[US3]`)

---

## Phase 1: Foundational (Pure Layout Hit-Map & Mouse Actions)

**Purpose**: Establish shared pure geometry (`LayoutHitMap`) and `Action` variants before wiring workspace, modal, or terminal event-loop behaviors.

- [X] T001 Create pure `LayoutHitMap` (`too_small`, `views_area`, `lists_area`, `lists_content`, `repos_area`, `repos_content`, `detail_area`, `modal_area`, `modal_content` per `data-model.md#LayoutHitMap`) and `MouseTarget` enum in `src/ui/hit_map.rs`, exporting it from `src/ui/mod.rs`
- [X] T002 Extract/share modal outer and inner content `Rect` computation helpers in `src/ui/modal/mod.rs` so `src/ui/hit_map.rs` and `ui::modal::render()` use identical modal geometry
- [X] T003 [P] Add mouse `Action` variants (`SelectViewRow`, `SelectListRow`, `SelectRepoRow`, `ScrollLists`, `ScrollRepos`, `ModalClickItem`, `ModalScroll` per `data-model.md#New-Action-Variants`) in `src/app/action.rs`

**Checkpoint**: `LayoutHitMap` and `Action` variants compile and share a single geometry source with `ui::render()`.

---

## Phase 2: User Story 1 — Point-and-Click & Scroll Navigation Across Main Panes (Priority: P1)  MVP

**Goal**: Single-click focuses and selects Views, Star Lists, and Repository rows; wheel scroll scrolls any workspace pane without requiring prior focus; keyboard navigation continues seamlessly.

**Independent Test**: Unit tests verify `LayoutHitMap` hit-testing, `map_mouse_to_action()` for left-click and scroll, and `app::update()` state transitions across wide/compact layouts, empty lists, and alternating mouse/keyboard inputs.

- [X] T004 [US1] Implement `input::map_mouse_to_action(mouse, area, state)` for workspace left-clicks (`ViewsRow`, `ListsRow`, `ListsPane`, `ReposRow`, `ReposPane`, `DetailPane`) and wheel scroll (`ScrollUp`/`ScrollDown`), ignoring `Moved`/`Drag`/`Up`/non-left clicks in `src/input.rs`
- [X] T005 [US1] Implement pure workspace mouse handlers (`SelectViewRow`, `SelectListRow`, `SelectRepoRow`, `ScrollLists`, `ScrollRepos`) in `src/app/update.rs`, respecting pagination offsets, active filter, empty lists, and sync/push guards
- [X] T006 [P] [US1] Add deterministic unit tests for `LayoutHitMap::compute()` (wide, compact, `< 60x16` guard, out-of-bounds coordinates) in `src/ui/hit_map.rs`
- [X] T007 [P] [US1] Add deterministic unit tests for workspace click/scroll mapping, ignored gestures (`Moved`/`Drag`/`Up`), and mouse+keyboard state parity in `src/input.rs` and `src/app/update.rs`

**Checkpoint**: Main workspace mouse navigation is 100% pure, tested, and matches keyboard state transitions.

---

## Phase 3: User Story 2 — Mouse Interaction in Modals & Overlays (Priority: P2)

**Goal**: When any modal is active, mouse events are strictly isolated to the modal; list/picker modals support click-to-select (or toggle in `ManageLists`); scrollable modals support wheel scroll; non-blocking modals dismiss on backdrop click while destructive/sync-blocking modals ignore backdrop clicks.

**Independent Test**: Unit tests verify modal event isolation (zero workspace leak), item click selection/toggling, modal wheel scroll clamping, and backdrop dismissal vs. guarded modals (`ConfirmDeleteList`, `ConfirmPush`, `PushInProgress`, `ConfirmQuit`, onboarding/validating `AccountAuth`).

- [X] T008 [US2] Extend `input::map_mouse_to_action()` in `src/input.rs` to route modal hits (`ModalItem`, `ModalBody`, `ModalBackdrop`) with strict isolation from workspace panes and guarded backdrop rules
- [X] T009 [US2] Implement `ModalClickItem` and `ModalScroll` handlers in `src/app/modal_update.rs` for `ManageLists` (toggle checkbox + select), `SortPicker`, `ThemePicker`, `Help`, `RepoDetail`, and `ListDetail`
- [X] T010 [P] [US2] Add deterministic unit tests for modal click isolation, item selection/toggling, scroll clamping, and backdrop dismissal vs. guarded modal retention in `src/input.rs` and `src/app/modal_update.rs`

**Checkpoint**: All modals handle mouse clicks, scrolls, and backdrop rules safely with zero event leakage.

---

## Phase 4: User Story 3 — Keyboard-First Ergonomics, Mouse Capture Lifecycle & Help Documentation (Priority: P1)

**Goal**: Enable always-on mouse capture during TUI sessions, guarantee clean restoration on exit or panic, dispatch `Event::Mouse` in the main loop, and document mouse usage + `Shift`/`Option`+drag native text selection in the Help modal.

**Independent Test**: `TerminalGuard` and `install_panic_hook` pair `EnableMouseCapture` with `DisableMouseCapture`; `Event::Mouse` dispatches through `input::map_mouse_to_action()` -> `update()`; Help modal renders mouse usage and text-selection tip.

- [X] T011 [US3] Pair `EnableMouseCapture` in `TerminalGuard::enter()` with `DisableMouseCapture` in `TerminalGuard::drop()` and `install_panic_hook()`, and wire `Event::Mouse(mouse)` dispatch in `src/main.rs`
- [X] T012 [P] [US3] Document mouse navigation (click, scroll, backdrop dismiss) and native terminal text selection (`Shift`/`Option`+drag) in `src/ui/modal/help.rs`

**Checkpoint**: Full end-to-end mouse support is wired cleanly into the TUI with guaranteed terminal cleanup and clear Help documentation.

---

## Phase 5: Polish & Mandatory Quality Gates

**Purpose**: Verify all four non-negotiable project quality gates and manual smoke scenarios from `quickstart.md`.

- [X] T013 Run all four mandatory quality gates: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete`
- [X] T014 Review diff against `specs/019-mouse-support/spec.md` and `specs/019-mouse-support/quickstart.md` (confirming zero new dependencies, zero `unwrap`/`expect` in non-test code, and `PROMPTS.md`/`SCRATCH.txt` untouched)

---

## Dependencies & Execution Order

- **Phase 1 (T001–T003)** blocks Phases 2–4; T003 runs in parallel with T001–T002.
- **Phase 2 (US1: T004–T007)** is the MVP; T006–T007 can run in parallel once T004–T005 are in place.
- **Phase 3 (US2: T008–T010)** depends on T001–T004; T010 runs in parallel across test modules.
- **Phase 4 (US3: T011–T012)** depends on T004 and T008 for `Event::Mouse` dispatch; T012 (`help.rs`) is independent and parallelizable.
- **Phase 5 (T013–T014)** runs after all implementation tasks complete.

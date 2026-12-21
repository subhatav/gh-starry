# Tasks: Ergonomic Keybindings, Selection-Mode Ribbon, and Dynamic Modal Sizing

**Input**: Design documents from `specs/008-ergonomic-keybindings-modals/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `quickstart.md`

**Tests**: Unit and `TestBackend` rendering tests are included per Constitution Principle III & V (`cargo nextest run`).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (`[US1]`, `[US2]`, `[US3]`)
- Exact file paths included in every task

---

## Phase 1: Foundational (Elm/TEA State & Action Extensions)

**Purpose**: Extend `ModalState` and `Action` cleanly for scrollable modals before UI and keybinding work.

- [X] T001 [P] Add `Action::ModalPageUp` and `Action::ModalPageDown` variants in `src/app/action.rs`
- [X] T002 [P] Upgrade `ModalState::Help` to `ModalState::Help { scroll: u16 }` (per `data-model.md` `ModalState.Help.scroll`) in `src/app/state.rs`
- [X] T003 Handle `ModalState::Help { scroll }` and `Action::ModalPageUp` / `Action::ModalPageDown` (plus `ModalMoveUp` / `ModalMoveDown` for `Help` and `RepoDetail`, and page-jump for `ManageLists`) in `src/app/update.rs`

**Checkpoint**: State and pure `update()` compile and handle scrollable modal actions.

---

## Phase 2: User Story 1 - Ergonomic, Case-Insensitive Keybindings & Arrow Reordering (Priority: P1)  MVP

**Goal**: Eliminate all uppercase/lowercase shortcut collisions, move repo reordering to `Alt+Up`/`Alt+Down`, and make all single-letter command shortcuts case-insensitive while preserving case in text inputs.

**Independent Test**: Unit tests for `map_key_to_action` covering lowercase/uppercase parity across normal mode and modals, `Alt+Up`/`Alt+Down` reordering, `r`/`R` global refresh, `c`/`C` rename list, `s`/`S` sort picker, `v`/`V` reverse order, and case preservation in text inputs.

- [X] T004 [US1] Update `map_key_to_action` in `src/main.rs` to map `(KeyCode::Up, KeyModifiers::ALT)` → `Action::MoveRepoUp` and `(KeyCode::Down, KeyModifiers::ALT)` → `Action::MoveRepoDown`, normalize single-letter shortcuts via `to_ascii_lowercase()` in normal mode and non-text-input modals (`r`/`R` = Refresh, `c`/`C` = Rename List, `s`/`S` = Sort Picker, `v`/`V` = Reverse Order, `d`/`D` = Delete List, `p`/`P` = Push Order, `a`/`A` = Account Modal, `u`/`U` = Undo, `j`/`J`, `k`/`K`, `h`/`H`, `l`/`L`, `m`/`M`, `n`/`N`, `e`/`E`, `o`/`O`, `i`/`I`, `q`/`Q`, `y`/`Y`), map `PgUp`/`PgDn` in scrollable modals to `ModalPageUp`/`ModalPageDown`, and preserve exact character case in text-input modals and `/` filter mode
- [X] T005 [P] [US1] Update all inline keybinding hints in status/toast/error messages (e.g., `Press 'a' to enter a GitHub token`, `Press 'p' to push`, etc.) across `src/main.rs` and `src/app/update.rs`
- [X] T006 [P] [US1] Update Help (`?`) modal shortcut reference text in `src/ui/modal.rs` to accurately document `Alt+↑/↓`, `c` (Rename), `d` (Delete), `v` (Reverse), `p` (Push), `a` (Account), and case-insensitive single-letter shortcuts
- [X] T007 [US1] Add deterministic unit tests for `map_key_to_action` in `src/main.rs` covering `Alt+Up`/`Alt+Down`, case-insensitive normal-mode and modal shortcuts, `r`/`c` and `s`/`v` separation, and exact case preservation in text-input modals and filter editing

**Checkpoint**: User Story 1 is complete and verified independently.

---

## Phase 3: User Story 2 - Dynamically Context-Aware Bottom Keybinding Ribbon (Priority: P1)

**Goal**: Replace the static bottom footer with a pure, dynamically context-aware ribbon that adapts to Selection Mode, Unsaved Order state, and focused pane (Views vs. Lists vs. Repos).

**Independent Test**: Unit tests for `RibbonContext::from_state` and `TestBackend` rendering tests across all 5 ribbon contexts plus narrow (60-col) terminal width.

- [X] T008 [P] [US2] Add a selection-mode ribbon highlight style (reusing existing palette) in `src/ui/theme.rs`
- [X] T009 [US2] Implement `RibbonContext` (per `data-model.md` `RibbonContext`) and `RibbonContext::from_state(&AppState)` plus context-aware ribbon rendering in `src/ui/detail_pane.rs`:
  - `SelectionMode { count }` (highest priority): visually highlighted bar showing `{count} selected | [m] Assign to Lists  [Space] Toggle  [Esc] Clear`
  - `UnsavedOrder`: prominently surfaces `[p] Push Order  [u] Undo Order` alongside `[Alt+↑/↓] Reorder  [s] Sort  [v] Reverse  [?] Help`
  - `ViewsFocused`: Views-appropriate hints without Star List CRUD hints
  - `ListsFocused`: Star List CRUD hints (`[n] New  [c] Rename  [d] Delete  [Tab] Repos  [r] Sync  [?] Help`)
  - `ReposFocused { in_star_list }`: Repos hints including `[Alt+↑/↓] Reorder  [v] Reverse` when inside a Star List
- [X] T010 [US2] Add unit tests for `RibbonContext::from_state` priority order and `TestBackend` rendering tests across Views, Lists, Repos, Selection Mode, Unsaved Order, and 60-col narrow width in `src/ui/detail_pane.rs`

**Checkpoint**: User Story 2 is complete and verified independently.

---

## Phase 4: User Story 3 - Dynamic Content-Aware Modal Sizing & Vertical Scrolling (Priority: P2)

**Goal**: Compute width and height dynamically from actual content and terminal bounds for every modal, eliminating clipped text and excessive bottom padding, and supporting vertical scrolling when content exceeds available height.

**Independent Test**: Pure unit tests for `compute_modal_rect` / `wrapped_line_count` and `TestBackend` rendering tests across 60×16, 100×30, and 160×50 terminals for short, long, and overflowing modals (including Manage Lists with 0, 2, and 30 lists, Confirm Push with long names/warnings, Help, and Repo Detail).

- [X] T011 [US3] Implement pure `ModalDimensions` (per `data-model.md` `ModalDimensions.rect`, `ModalDimensions.inner_width`, `ModalDimensions.inner_height`, `ModalDimensions.scrollable`), `wrapped_line_count`, and `compute_modal_rect` helpers in `src/ui/modal.rs`
- [X] T012 [US3] Refactor `ManageLists` and `SortPicker` modals in `src/ui/modal.rs` to use dynamic content-aware sizing (accommodating longest item name, snug height for short lists, clamped + vertically scrollable via `ListState` for 25+ lists, clean empty-state handling for 0 lists)
- [X] T013 [US3] Refactor `ConfirmPush`, `ConfirmDeleteList`, `ConfirmQuit`, `PushInProgress`, `CreateList`, `RenameList`, `Export`, and `AccountAuth` modals in `src/ui/modal.rs` to use dynamic content-aware sizing with `Wrap { trim: true }` on prose lines so no text or action hints are clipped and no excessive trailing empty rows appear
- [X] T014 [US3] Refactor `Help` and `RepoDetail` modals in `src/ui/modal.rs` to use dynamic content-aware sizing with vertical scrolling (`Paragraph::scroll((clamped_scroll, 0))`), clamping scroll offsets cleanly to max scroll and surfacing a compact `[j/k] Scroll` indicator when `scrollable` is true
- [X] T015 [US3] Add pure unit tests for `compute_modal_rect` and `wrapped_line_count`, plus `TestBackend` rendering tests across 60×16, 100×30, and 160×50 terminals for Manage Lists (0, 2, 30 items), Confirm Push (long name + rate-limit warning), Help (scrolled on 60×16), Repo Detail, and Account Auth in `src/ui/modal.rs`

**Checkpoint**: User Story 3 is complete and verified independently.

---

## Phase 5: Polish & Mandatory Quality Gates

**Purpose**: Verify zero warnings, zero unused dependencies, formatting, and all tests passing per Constitution Principle V.

- [X] T016 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete`, fixing any formatting, pedantic clippy, or test issues across all modified files

---

## Dependencies & Execution Order

- **Phase 1 (Foundational)**: T001, T002 can run in parallel; T003 depends on T001 and T002.
- **Phase 2 (US1 - Keybindings)**: Depends on Phase 1 (for `ModalPageUp`/`ModalPageDown` and `ModalState::Help { scroll }`). T005 and T006 can run in parallel with T004.
- **Phase 3 (US2 - Context-Aware Ribbon)**: Independent of Phase 2 (only touches `src/ui/theme.rs` and `src/ui/detail_pane.rs`), can run in parallel with US1 or US3.
- **Phase 4 (US3 - Dynamic Modal Sizing)**: Depends on Phase 1 (for `ModalState::Help { scroll }`). T011 blocks T012–T015.
- **Phase 5 (Polish & Gates)**: Depends on Phases 2, 3, and 4.

# Tasks: Unified Star List Create/Edit & Details Modals and Compact Resizable Repo Detail Modal

**Input**: Design documents from `specs/011-list-modals-repo-detail-polish/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `quickstart.md`

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: Maps to user story (`[US1]`, `[US2]`, `[US3]`)
- Exact file paths included in every task

---

## Phase 1: Foundational (Shared State, Actions & Exports)

**Purpose**: Establish shared modal state types and actions in `src/app/` that unblock US1, US2, and US3 cleanly under TEA.

- [X] T001 Define `ListFormMode` (`Create`, `Edit { list_id }`) and rename `EditListField` to `ListFormField` (`Name`, `Description`, `Privacy`), replacing `ModalState::CreateList` and `ModalState::EditList` with `ModalState::ListForm`, adding `ModalState::ListDetail { scroll }`, and adding `width_pct` + `height_pct: Option<u16>` to `ModalState::RepoDetail` per `data-model.md` (`ModalState.ListForm`, `ModalState.ListDetail`, `ModalState.RepoDetail`) in `src/app/state.rs`
- [X] T002 Update `src/app/mod.rs` re-exports to export `ListFormField` and `ListFormMode` instead of `EditListField`
- [X] T003 Update `Action` and `Effect` in `src/app/action.rs`: add `Action::OpenListDetail`, rename `EditList*` actions to `ListFormNextField`/`ListFormPrevField`/`ListFormTogglePrivacy`, add `WidenRepoDetail`/`NarrowRepoDetail`/`GrowRepoDetail`/`ShrinkRepoDetail`/`ResetRepoDetailSize`, and extend `Effect::CreateList` with `description: Option<String>` and `is_private: bool` per `data-model.md` (`Effect.CreateList`)

**Checkpoint**: Core TEA types compile cleanly once handlers are updated in US1–US3.

---

## Phase 2: User Story 1 - Unified New and Edit Star List Form (Priority: P1)  MVP

**Goal**: Creating a new Star List shares 100% of the form layout, field navigation, privacy toggle, and validation logic with Edit Star List, submitting Name, Description, and Privacy in a single GitHub mutation.

**Independent Test**: Open Create List (`n`) and Edit List (`c`) in unit tests and `TestBackend`; verify identical 3-field layout, `Tab`/`Shift+Tab`/`Up`/`Down` cycling, `Space` privacy toggle, empty-name validation, and `Effect::CreateList { name, description, is_private }` emission.

- [X] T004 [P] [US1] Extend `CREATE_USER_LIST_MUTATION` in `src/github/queries.rs` to accept `$name: String!`, `$description: String`, and `$isPrivate: Boolean!`
- [X] T005 [US1] Extend `GitHubClient::create_user_list` in `src/github/client.rs` to accept `(name: &str, description: Option<&str>, is_private: bool)` and wire `Effect::CreateList` in `src/main.rs`
- [X] T006 [US1] Unify Create/Edit input handling, field cycling, privacy toggle, validation, and submission for `ModalState::ListForm` in `src/app/modal_update.rs` and `src/app/update.rs`
- [X] T007 [US1] Update modal keybinding dispatch in `src/main.rs` so `ModalState::ListForm` handles typing, backspace, `Tab`/`Shift+Tab`/`Up`/`Down`, `Space` (on `ListFormField::Privacy`), `Enter`, and `Esc` through one shared match arm
- [X] T008 [US1] Replace separate Create/Edit renderers with a single unified `render_list_form_modal` in `src/ui/modal.rs` parameterized by `ListFormMode` (title & submit hint only)
- [X] T009 [US1] Add/update unit and `TestBackend` tests for unified `ListForm` (Create + Edit modes, validation, privacy toggle, `Effect::CreateList` payload) in `src/app/modal_update.rs` and `src/ui/modal.rs`

**Checkpoint**: User Story 1 is complete and independently verifiable.

---

## Phase 3: User Story 2 - Star List Details Modal (Priority: P2)

**Goal**: Pressing `i` or `Enter` while focused on the Lists pane opens a read-only List Details modal showing full name, description (or muted placeholder), privacy status, and repo count—including a concise summary for virtual "All Starred".

**Independent Test**: Focus a user Star List and "All Starred" in unit/`TestBackend` tests, dispatch `i`/`Enter`, verify rendered metadata, scrolling (`j`/`k`/`Up`/`Down`), and dismissal (`Esc`/`q`/`Enter`).

- [X] T010 [US2] Handle `Action::OpenListDetail` and `ModalState::ListDetail` scroll/close transitions in `src/app/update.rs` and `src/app/modal_update.rs`
- [X] T011 [US2] Make `i` and `Enter` keybindings focus-aware in `src/main.rs` (`PaneFocus::Lists` -> `Action::OpenListDetail`, `PaneFocus::Repos` -> `Action::OpenRepoDetail`) and add `ModalState::ListDetail` key handling (`j`/`k`/`Up`/`Down`/`PgUp`/`PgDn`, `Esc`/`q`/`Enter`/`i`)
- [X] T012 [US2] Implement `render_list_detail` in `src/ui/modal.rs` displaying full name, description (or muted `"No description"`), privacy status (`Public`/`Private`), and repo count for Star Lists, plus concise read-only summary (`"All Starred"`, `"All your starred GitHub repositories"`, total starred count) for `SidebarEntry::AllStarred`, with zero unnecessary allocations in `view()`
- [X] T013 [US2] Add unit and `TestBackend` tests for `ModalState::ListDetail` (Star List with description, Star List without description, virtual "All Starred", scrolling, dismissal) in `src/ui/modal.rs` and `src/main.rs`

**Checkpoint**: User Story 2 is complete and independently verifiable.

---

## Phase 4: User Story 3 - Compact, Interactively Resizable Repo Details Modal without Topics (Priority: P2)

**Goal**: Repo Details modal opens at ~58% width with compact content-fit height, omits topics, and supports interactive `[`/`]` (width), `-`/`+`/`=` (height), and `0` (reset) resizing strictly clamped to terminal bounds.

**Independent Test**: Open `ModalState::RepoDetail` on a repo with topics; verify zero topics rendered, compact ~58% width and content-fit height default, interactive width/height resizing, reset (`0`), and panic-free clamping at `40×12` and `200×60`.

- [X] T014 [US3] Remove topics rendering from `build_repo_detail_lines` in `src/ui/modal.rs`
- [X] T015 [US3] Implement `WidenRepoDetail`, `NarrowRepoDetail`, `GrowRepoDetail`, `ShrinkRepoDetail`, and `ResetRepoDetailSize` pure state transitions in `src/app/update.rs` / `src/app/modal_update.rs` and bind `[`, `]`, `-`, `+`/`=`, `0` inside `ModalState::RepoDetail` in `src/main.rs` (removing obsolete single-percent `detail_modal_size_pct` if unused)
- [X] T016 [US3] Update `render_repo_detail` and rect calculation in `src/ui/modal.rs` to default to 58% width and content-fit height (capped at 65% terminal height), apply interactive width/height overrides clamped strictly to terminal bounds (`data-model.md` Geometry Clamping Invariants), and update the Repo Details footer hint to show `[ / ]` width, `- / +` height, `0` reset
- [X] T017 [US3] Add unit and `TestBackend` tests verifying no topics are rendered, compact default dimensions, interactive width/height resizing + `0` reset, and panic-free clamping on small (`40×12`) and large (`200×60`) terminals in `src/ui/modal.rs` and `src/app/modal_update.rs`

**Checkpoint**: User Story 3 is complete and independently verifiable.

---

## Phase 5: Polish, Help Documentation & Mandatory Quality Gates

**Purpose**: Ensure help modal, keybinding hints, and all four constitution quality gates pass cleanly.

- [X] T018 [P] Update Help modal content in `src/ui/modal.rs` (and any footer hints in `src/ui/status_bar.rs` if applicable) to document focus-aware `i`/`Enter` (List Details vs Repo Details) and Repo Details resize keys (`[`/`]`, `-`/`+`, `0`)
- [X] T019 Run all four mandatory quality gates: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete`

---

## Dependencies & Execution Order

- **Phase 1 (T001–T003)** blocks Phases 2, 3, and 4.
- **Phase 2 (US1: T004–T009)**, **Phase 3 (US2: T010–T013)**, and **Phase 4 (US3: T014–T017)** are independent after Phase 1 and can be implemented sequentially or in parallel (noting shared files `src/main.rs`, `src/app/modal_update.rs`, `src/ui/modal.rs`).
- **Phase 5 (T018–T019)** runs after Phases 2–4.

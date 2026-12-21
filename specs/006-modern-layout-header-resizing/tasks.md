# Tasks: Modern Layout Overhaul, Top Status Header, and Responsive Resizing

**Input**: Design documents from `/specs/006-modern-layout-header-resizing/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `quickstart.md`

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Maps to user stories in `spec.md` (`US1`, `US2`, `US3`, `US4`)
- All file paths are relative to repository root.

---

## Phase 1: Foundational (Shared Theme & State Primitives)

**Purpose**: Shared rounded-border theme helpers and pure `AppState`/`Action` extensions required by multiple user stories.

- [X] T001 [P] Add `rounded_block(title: &str, focused: bool)` helper (using `BorderType::Rounded`) and header bar styling helpers in `src/ui/theme.rs`
- [X] T002 [P] Add `ResizeSidebarShrink`, `ResizeSidebarGrow`, and `OpenRepoDetail` variants to `Action` in `src/app/action.rs`
- [X] T003 Add `sidebar_width_pct: u16` (per `data-model.md` `AppState.sidebar_width_pct`) and `Modal::RepoDetail { scroll: u16 }` (per `data-model.md` `Modal::RepoDetail`) to `src/app/state.rs`

**Checkpoint**: Shared theme helper and pure TEA state/action definitions compile cleanly.

---

## Phase 2: User Story 1 - Top Header Bar & Modernized Visual Hierarchy (Priority: P1)  MVP

**Goal**: Render a 3-zone Top Header Bar (app title + `@username` left, live status/sync/toast center, responsively abbreviated Rate Limit right), apply rounded borders across all panes and modals, and remove status/rate-limit from the bottom bar.

**Independent Test**: Render frames at `120x36` and `65x22` via `TestBackend`; verify Top Header Bar displays all 3 zones without horizontal overflow or clipping, rounded borders frame every pane/modal, and the bottom bar shows only contextual keybinding hints.

- [X] T004 [P] [US1] Create `src/ui/header.rs` with 3-zone Top Header Bar rendering and pure `format_rate_limit(rl: Option<&RateLimit>, area_width: u16)` responsive abbreviation helper
- [X] T005 [US1] Export `pub mod header;` and add Top Header Bar (`Constraint::Length(1)`) as the top vertical slot in `src/ui/mod.rs`
- [X] T006 [P] [US1] Remove status/toast and rate-limit rendering from the bottom footer bar and apply rounded borders in `src/ui/detail_pane.rs`
- [X] T007 [P] [US1] Apply `theme::rounded_block` to the repository table pane in `src/ui/repos_pane.rs`
- [X] T008 [P] [US1] Apply `BorderType::Rounded` to all existing modal dialogs in `src/ui/modal.rs`
- [X] T009 [US1] Add unit tests for `format_rate_limit` across standard (`120`), narrow (`75`), and minimum (`60`) widths and `TestBackend` Top Header Bar rendering in `src/ui/header.rs`

**Checkpoint**: Top Header Bar, rounded borders, and decluttered bottom bar are complete and independently testable.

---

## Phase 3: User Story 2 - Split Left Sidebar (Views & Lists) with Balanced Default Width (Priority: P1)

**Goal**: Widen the default left sidebar to ~30% (clamped within min/max bounds) and split it vertically into a compact top `Views` box (`All Stars`, `Uncategorized`) and a scrollable bottom `Lists` box with seamless vertical navigation.

**Independent Test**: Render the sidebar with 0 lists and with 10+ lists at `120x36`; verify ~30% default width, separate `Views` and `Lists` rounded boxes with item counts, and seamless `j`/`k` navigation across the boundary.

- [X] T010 [US2] Add pure `compute_sidebar_width(total_width: u16, pct: u16) -> u16` helper (clamped to min/max column bounds) and wire `state.sidebar_width_pct` into the horizontal split in `src/ui/mod.rs`
- [X] T011 [US2] Refactor `src/ui/lists_pane.rs` to split the sidebar vertically into a fixed-height `Views` rounded box (`All Stars`, `Uncategorized`) and a scrollable `Lists` rounded box (with empty-state hint when 0 lists) while preserving unified `selected_list_index` navigation and active-box focus styling
- [X] T012 [US2] Add unit tests for `compute_sidebar_width` bounds (narrow, default 120, ultra-wide 240) in `src/ui/mod.rs` and `TestBackend` split-sidebar rendering in `src/ui/lists_pane.rs`

**Checkpoint**: Split `Views` / `Lists` sidebar at ~30% default width is complete and independently testable.

---

## Phase 4: User Story 3 - Wrapped Repository Descriptions & Repo Detail Modal (Priority: P2)

**Goal**: Enable 2–3 line word-wrapping for repository descriptions in the bottom detail pane and add a scrollable Repo Detail modal (`Enter` or `i`) displaying full description, all topics, primary language, star count, Star List memberships, and URL.

**Independent Test**: Select a repository with a 250+ char description and multiple topics/lists; verify multi-line wrapping in the detail pane; press `Enter` or `i` to open Repo Detail modal, scroll with `j`/`k`, and close with `Esc`/`q`/`Enter`/`i`.

- [X] T013 [US3] Update bottom detail pane height and enable `Paragraph::wrap(Wrap { trim: true })` for 2–3 line description wrapping in `src/ui/detail_pane.rs` and `src/ui/mod.rs`
- [X] T014 [US3] Implement pure `Action::OpenRepoDetail`, `Modal::RepoDetail` scroll (`ModalListUp`/`ModalListDown` with saturating arithmetic per `data-model.md` `Modal::RepoDetail`), and close (`ModalCancel`) transitions in `src/app/update.rs`
- [X] T015 [US3] Implement centered rounded Repo Detail modal renderer (full name, wrapped description, all topics, language, stars, list memberships, URL, scroll offset, and fallback labels for missing metadata) in `src/ui/modal.rs`
- [X] T016 [US3] Map `Enter` (on `FocusPane::Repos`) and `i` (either main pane) to `Action::OpenRepoDetail`, `Enter` (on `FocusPane::Lists`) to focus repos, and `j`/`k`/`Up`/`Down`/`Esc`/`q`/`Enter`/`i` inside `Modal::RepoDetail` in `src/main.rs`
- [X] T017 [US3] Add unit tests in `src/app/update.rs` for `OpenRepoDetail` (with repo selected vs. empty repo list), scroll saturation, and close, plus `TestBackend` rendering tests for wrapped detail pane and Repo Detail modal

**Checkpoint**: Wrapped detail descriptions and Repo Detail modal are complete and independently testable.

---

## Phase 5: User Story 4 - Interactive Pane Resizing & Graceful Small-Terminal Handling (Priority: P2)

**Goal**: Support `[` and `]` interactive sidebar resizing in normal mode and render a centered "Terminal too small" screen whenever terminal dimensions drop below `60x16`.

**Independent Test**: Dispatch `[` and `]` repeatedly to verify step & min/max clamping; render via `TestBackend` at `59x16`, `60x15`, and `0x0` to verify the centered "Terminal too small" fallback with zero panics, then render at `60x16` to verify full workspace restoration.

- [X] T018 [US4] Implement pure `Action::ResizeSidebarShrink` and `Action::ResizeSidebarGrow` handlers clamping `AppState.sidebar_width_pct` (per `data-model.md` `AppState.sidebar_width_pct`) in `src/app/update.rs`
- [X] T019 [US4] Map `[` and `]` in normal navigation mode (inactive during modals and search/filter input) to `Action::ResizeSidebarShrink` / `Action::ResizeSidebarGrow` in `src/main.rs`
- [X] T020 [US4] Add `MIN_TERMINAL_WIDTH` (`60`) and `MIN_TERMINAL_HEIGHT` (`16`) guard at the start of `ui::render` rendering a centered, panic-free "Terminal too small" message (showing current vs. `60x16`) in `src/ui/mod.rs`
- [X] T021 [US4] Add unit tests in `src/app/update.rs` for `[` / `]` step and min/max clamping, and `TestBackend` tests in `src/ui/mod.rs` for `59x16`, `60x15`, `0x0`, and `60x16` recovery

**Checkpoint**: Interactive resizing and small-terminal guard are complete and independently testable.

---

## Phase 6: Polish & Quality Gates

**Purpose**: Keybinding hint updates, help modal documentation, and mandatory constitutional quality gates.

- [X] T022 [P] Update bottom keybinding hints in `src/ui/detail_pane.rs` and the Help modal keybinding reference in `src/ui/modal.rs` to document `[`/`]` (resize) and `Enter`/`i` (repo detail)
- [X] T023 Run all four mandatory constitutional quality gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) and verify zero warnings or failures

---

## Dependencies & Execution Order

- **Phase 1 (Foundational)**: T001, T002, T003 must complete before User Story phases.
- **Phase 2 (US1 - Top Header & Rounded Borders)**: Independent after Phase 1. T004, T006, T007, T008 can run in parallel.
- **Phase 3 (US2 - Split Sidebar & 30% Width)**: Depends on Phase 1 (and T005 in `src/ui/mod.rs`).
- **Phase 4 (US3 - Wrapped Detail & Repo Detail Modal)**: Depends on Phase 1 (and T006 in `src/ui/detail_pane.rs`).
- **Phase 5 (US4 - Interactive Resize & `<60x16` Guard)**: Depends on Phase 1 and T010 (`compute_sidebar_width`).
- **Phase 6 (Polish)**: Runs after US1–US4 are complete.

## Implementation Strategy

- **MVP First**: Complete Phase 1 + Phase 2 (US1) + Phase 3 (US2) for the modernized Top Header Bar, rounded borders, and split 30% sidebar.
- **Incremental Delivery**: Add Phase 4 (US3: wrapped descriptions + Repo Detail modal) and Phase 5 (US4: `[`/`]` resize + `<60x16` guard), then finish with Phase 6 quality gates.

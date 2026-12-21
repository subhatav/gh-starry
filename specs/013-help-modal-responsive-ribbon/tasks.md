# Tasks: Redesigned Help Modal and Responsive Bottom Keybinding Ribbon

**Input**: Design documents from `/specs/013-help-modal-responsive-ribbon/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, quickstart.md

**Tests**: Deterministic unit tests are included to satisfy Constitution Principle III (Elm-Style TEA) and Principle V (Mandatory Quality Gates) and verify SC-001 through SC-005.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2)
- Include exact file paths in descriptions

## Phase 1: Foundational (Shared Theme Helpers)

**Purpose**: Provide clean key-only platform-specific reorder helpers in `src/ui/theme.rs` used by both the Help modal (US1) and the responsive bottom keybinding ribbon (US2).

- [X] T001 Add key-only platform reorder helpers (`format_reorder_help_keys`, `reorder_help_keys`, `format_reorder_ribbon_key`, `reorder_ribbon_key`) and update existing tests in `src/ui/theme.rs` so both Help modal entries and `RibbonItem.key` (per `data-model.md`) can measure exact key token display width without embedded padding or trailing spaces.

**Checkpoint**: Theme helpers ready — User Story 1 and User Story 2 can now proceed in parallel.

---

## Phase 2: User Story 1 - Clean, Aligned Help Modal (Priority: P1)  MVP

**Goal**: Redesign the Help modal in `src/ui/modal.rs` with structured sections, dynamically computed Unicode-aware two-column alignment, a clean title without `gh-starry`, and updated `sidebar` wording.

**Independent Test**: Render the Help modal via `TestBackend` and pure line-builder unit tests at compact (60×20), standard (80×24), and wide (140×40) sizes; verify uniform description column alignment across all sections, absence of `gh-starry` in the title, and `sidebar` wording (no `left sidebar`).

### Implementation for User Story 1

- [X] T002 [P] [US1] Define structured `HelpEntry` (`HelpEntry.keys`, `HelpEntry.description`) and `HelpSection` (`HelpSection.title`, `HelpSection.entries`) per `data-model.md` in `src/ui/modal.rs`, updating the `[ / ]` description to `"Shrink / widen sidebar split"` and using `theme::reorder_help_keys()` for the platform-specific reorder entry.
- [X] T003 [US1] Implement pure `build_help_lines()` helper in `src/ui/modal.rs` that computes `max_key_width` via `Span::raw(keys).width()`, applies a 2-space left indent and 2-column gutter (`max_key_width - key_width + 2`), and styles section headers (`theme::modal_border()`), keybindings (`theme::key_hint()`), and descriptions cleanly.
- [X] T004 [US1] Update `render_help_modal()` in `src/ui/modal.rs` to use `build_help_lines()` and replace the modal title with `" Help (? or Esc to close) "` (and `" Help ([j/k] Scroll, Esc to close) "` when scrollable), preserving existing vertical scrolling and auto-sizing behavior.
- [X] T005 [US1] Add deterministic unit tests in `src/ui/modal.rs` verifying Help modal two-column alignment (all descriptions start at the exact same display column with ≥ 2 spaces separation), absence of `"gh-starry"` in both scrollable and non-scrollable titles, `"sidebar"` wording (zero `"left sidebar"`), and panic-free rendering at 60×20, 80×24, and 140×40.

**Checkpoint**: User Story 1 is complete and independently verifiable.

---

## Phase 3: User Story 2 - Responsive Bottom Keybinding Ribbon (Priority: P1)

**Goal**: Refactor the bottom keybinding ribbon in `src/ui/detail_pane.rs` into a width-aware, priority-ordered `RibbonItem` layout engine that adapts cleanly to any terminal width (`0..=200+`) with a `[?] Help` fallback and zero mid-word clipping.

**Independent Test**: Sweep `build_ribbon_line(ctx, width)` across all 7 `RibbonContext` variants and widths `0..=200`; assert `line.width() <= usize::from(width)`, zero mid-word clipping, priority-ordered retention of mode actions, and `[?] Help` fallback for `width >= 8` (empty for `width < 8`).

### Implementation for User Story 2

- [X] T006 [P] [US2] Define `RibbonStyle` and `RibbonItem` (`RibbonItem.key`, `RibbonItem.label`, `RibbonItem.style`) and priority-ordered item lists for all 7 `RibbonContext` variants per `data-model.md` in `src/ui/detail_pane.rs`, using `theme::reorder_ribbon_key()` for reorder hints and including secondary wide-terminal hints (`[a] Account`, `[q] Quit`, etc.) at lower priority.
- [X] T007 [US2] Implement width-aware `build_ribbon_line(ctx: RibbonContext, max_width: u16) -> Line<'static>` in `src/ui/detail_pane.rs` using `Span::raw(...).width()` greedy packing with reserved trailing `[?] Help` anchor (`width >= 9` with leading margin, `width == 8` bare `[?] Help`, `width < 8` empty `Line::default()`).
- [X] T008 [US2] Wire `chunks[1].width` into `build_ribbon_line(ribbon_ctx, chunks[1].width)` inside `render()` in `src/ui/detail_pane.rs`.
- [X] T009 [US2] Update existing ribbon tests and add comprehensive width-sweep unit tests (`0..=200` across all 7 `RibbonContext` variants, narrow-width priority retention, `[?] Help` fallback, and wide-terminal full hint rendering) in `src/ui/detail_pane.rs`.

**Checkpoint**: User Story 2 is complete and independently verifiable.

---

## Phase 4: Polish & Quality Gates

**Purpose**: Verify zero unused helpers, clean formatting, strict pedantic lints, and all 4 mandatory quality gates.

- [X] T010 Remove any superseded unused helpers in `src/ui/theme.rs` (e.g., old `format_reorder_help_hint` / `reorder_help_hint` / `format_reorder_ribbon_hint` if no longer referenced) and run all 4 mandatory quality gates: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete`.

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Foundational)**: Starts immediately (`T001`).
- **Phase 2 (US1 - Help Modal)**: Depends on `T001`; `T002 -> T003 -> T004 -> T005`.
- **Phase 3 (US2 - Responsive Ribbon)**: Depends on `T001`; `T006 -> T007 -> T008 -> T009`.
- **Phase 4 (Polish & Quality Gates)**: Depends on Phase 2 and Phase 3 (`T010`).

### Parallel Opportunities

- After `T001` completes, **Phase 2 (`src/ui/modal.rs`)** and **Phase 3 (`src/ui/detail_pane.rs`)** touch completely separate files and can be implemented in parallel.

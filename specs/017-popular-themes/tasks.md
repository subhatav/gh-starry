# Tasks: Popular Themes & Semantic Theme Tokens

**Input**: Design documents from `/specs/017-popular-themes/`
**Prerequisites**: `plan.md` (required), `spec.md` (required), `research.md`, `data-model.md`, `quickstart.md`

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., `US1`, `US2`, `US3`)
- Include exact file paths in descriptions

---

## Phase 1: Foundational (Pure Domain Theme Types & Semantic Token Contract)

**Purpose**: Establish the pure domain theme types and centralized semantic token palette struct so all UI views and state transitions can be built cleanly without circular dependencies.

** CRITICAL**: No user story work can begin until this phase is complete.

- [X] T001 Create pure domain theme types (`ThemeFamily`, `ThemeVariant`, `ThemeId`, `ALL` rosters, `next`/`prev`/`toggle`/`display_name`) per `data-model.md` (`ThemeFamily`, `ThemeVariant`, `ThemeId.family`, `ThemeId.variant`) in `src/domain/theme.rs` and export `pub mod theme;` in `src/domain/mod.rs`
- [X] T002 Add `pub theme: ThemeId` (defaulting to `GitHub Dark`) per `data-model.md` (`AppState.theme`) in `src/app/state.rs`
- [X] T003 Refactor `src/ui/theme.rs` to define `ThemePalette` with all semantic tokens per `data-model.md` (`ThemePalette` surfaces, typography, borders, selection, status, badges/pills, and future interactive states: `hover_*`, `active_press_*`, `animation_accent`), implement `pub const fn palette(id: ThemeId) -> ThemePalette` for all 4 curated palettes (`GitHub Dark`, `GitHub Light`, `GruvBox Dark`, `GruvBox Light`), and expose semantic `Style` / `Block` helper methods on `&ThemePalette`

**Checkpoint**: Domain types and all 4 semantic `ThemePalette` definitions compile cleanly; `AppState::default().theme` is `GitHub Dark`.

---

## Phase 2: User Story 1 - Polished Default Theme on Startup (Priority: P1)  MVP

**Goal**: Replace raw ANSI defaults across every UI view with the active `ThemePalette` (defaulting to **GitHub Dark**), painting the root canvas surface and threading `&ThemePalette` into every pane, modal, header, ribbon, and fallback view.

**Independent Test**: Render the main interface, details pane, modals, and small-terminal fallback with `AppState::default()` (`GitHub Dark`) using `TestBackend` and verify zero hardcoded `Color::` calls exist outside `src/ui/theme.rs`.

### Implementation for User Story 1

- [X] T004 [US1] Resolve `let palette = theme::palette(state.theme);` once per frame in `src/ui/mod.rs`, fill the root terminal area with `palette.surface_style()`, update the small-terminal fallback view and bottom keybinding ribbon to use `&palette`, and pass `&palette` to child view renderers
- [X] T005 [P] [US1] Update header bar rendering in `src/ui/header.rs` to accept `&ThemePalette` and style title, username, selection badge, and unsaved badge exclusively via semantic palette methods
- [X] T006 [P] [US1] Update sidebar views/lists pane in `src/ui/lists_pane.rs` to accept `&ThemePalette` and style borders, highlights, and muted text exclusively via `&ThemePalette`
- [X] T007 [P] [US1] Update repository table pane in `src/ui/repos_pane.rs` to accept `&ThemePalette` and style borders, table headers, row highlights, and muted text exclusively via `&ThemePalette`
- [X] T008 [P] [US1] Update repository details pane in `src/ui/detail_pane.rs` to accept `&ThemePalette` and style borders, badges, headings, and body text exclusively via `&ThemePalette`
- [X] T009 [P] [US1] Update modal dispatcher and existing modals in `src/ui/modal/mod.rs`, `src/ui/modal/details.rs`, `src/ui/modal/forms.rs`, and `src/ui/modal/help.rs` to accept `&ThemePalette` and paint modal surfaces with `palette.surface_elevated_style()`

**Checkpoint**: User Story 1 complete — launching `gh-starry` renders 100% in **GitHub Dark** via semantic tokens with zero hardcoded colors in views.

---

## Phase 3: User Story 2 - Curated Popular Themes in Dark and Light Variants (Priority: P1)

**Goal**: Enable runtime switching across all 4 curated palettes (`GitHub`, `GruvBox` × `Dark`/`Light`) via the 2D Theme Picker modal (`t` to open, `↑`/`↓` or `j`/`k` for family, `←`/`→` or `h`/`l` for Dark/Light, live preview, `Enter` confirms, `Esc` reverts) with session-only state and zero disk writes.

**Independent Test**: Open Theme Picker via `t`, navigate 2D across families and Dark/Light variants, verify live preview updates `state.theme`, verify `Esc` restores `previous`, and verify `Enter` confirms while preserving active view, selection, filter, and staged reorder state.

### Implementation for User Story 2

- [X] T010 [US2] Add `Action::OpenThemePicker` in `src/app/action.rs`, add `ModalState::ThemePicker { previous, cursor_family, cursor_variant }` per `data-model.md` (`ModalState::ThemePicker.previous`, `ModalState::ThemePicker.cursor_family`, `ModalState::ThemePicker.cursor_variant`) in `src/app/state.rs`, and bind `KeyCode::Char('t')` in normal mode in `src/input.rs`
- [X] T011 [US2] Handle `Action::OpenThemePicker` in `src/app/update.rs` and implement 2D Theme Picker modal transitions (`↑`/`↓`/`j`/`k` family wrap + live preview, `←`/`→`/`h`/`l` Dark/Light toggle + live preview, `Enter` confirm + toast, `Esc` revert to `previous`) in `src/app/modal_update.rs`
- [X] T012 [US2] Create the 2D Theme Picker modal view (3 theme family rows × Dark/Light variant columns, active cell highlight, color swatch preview, and keybinding hints) in `src/ui/modal/theme_picker.rs` and wire it into `src/ui/modal/mod.rs`
- [X] T013 [US2] Document the `t` Theme Picker keybinding in the Help modal in `src/ui/modal/help.rs` and surface `[t] Theme` where appropriate in the bottom ribbon in `src/ui/mod.rs`

**Checkpoint**: User Story 2 complete — users can live-preview and switch between all 4 Dark/Light palettes in ≤ 3 keystrokes without losing state or writing to disk.

---

## Phase 4: User Story 3 - Semantic Token Consistency & Headless Verification (Priority: P2)

**Goal**: Verify complete semantic token coverage (including future hover/active/animation tokens), contrast sanity across all 4 Dark and Light palettes, and deterministic headless unit tests for domain types, 2D picker state transitions, and full-frame rendering.

**Independent Test**: Run `cargo nextest run` to execute all theme unit tests and headless `TestBackend` render tests across all 4 palettes without a TTY or network access.

### Tests & Verification for User Story 3

- [X] T014 [P] [US3] Add unit tests in `src/domain/theme.rs` verifying `ThemeId::default()` is `GitHub Dark`, `ThemeFamily::next`/`prev` wrapping, `ThemeVariant::toggle`, and `ThemeId::ALL` contains all 4 unique palettes
- [X] T015 [P] [US3] Add unit tests in `src/app/modal_update.rs` verifying `OpenThemePicker`, 2D navigation live preview, `Enter` confirmation, `Esc` rollback to `previous`, and preservation of selected list/repo/filter/staged reorder state
- [X] T016 [P] [US3] Add headless theme palette & rendering tests in `src/ui/theme.rs` verifying all 4 palettes define distinct surface/text/border/highlight/status/badge/hover/active/animation tokens with readable foreground-vs-background separation and render without panicking

---

## Phase 5: Polish & Mandatory Quality Gates

**Purpose**: Verify zero hardcoded colors outside `src/ui/theme.rs` and pass all four non-negotiable Constitution Principle V quality gates.

- [X] T017 Audit `src/ui/` to confirm `Color::` appears exclusively in `src/ui/theme.rs` (zero ad-hoc colors in views/modals)
- [X] T018 Run all four mandatory quality gates: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Foundational)**: No dependencies — start immediately (`T001 → T002 → T003`).
- **Phase 2 (US1 — Default Theme)**: Depends on Phase 1 (`T004`, then `T005–T009` in parallel).
- **Phase 3 (US2 — Theme Picker & 4 Palettes)**: Depends on Phase 1 and Phase 2 (`T010 → T011 → T012 → T013`).
- **Phase 4 (US3 — Token Consistency & Tests)**: Depends on Phase 3 (`T014`, `T015`, `T016` in parallel).
- **Phase 5 (Polish & Gates)**: Depends on Phase 4 (`T017 → T018`).

### Parallel Opportunities

- In **Phase 2**, `T005` (`header.rs`), `T006` (`lists_pane.rs`), `T007` (`repos_pane.rs`), `T008` (`detail_pane.rs`), and `T009` (`modal/*.rs`) touch independent files and can run in parallel after `T004`.
- In **Phase 4**, `T014`, `T015`, and `T016` touch independent test modules and can run in parallel.

### Implementation Strategy

- **MVP First**: Completing Phases 1–2 delivers **GitHub Dark** across 100% of the TUI via semantic tokens.
- **Full Feature**: Phase 3 adds the 2D Theme Picker modal (`t`) with live preview across all 4 Dark/Light palettes; Phases 4–5 lock in headless tests and all 4 quality gates.

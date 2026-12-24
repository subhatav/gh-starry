# Tasks: Lively TUI Animations, Alive Status Bar, Unified Modals & Quit Confirmation

**Input**: Design documents from `specs/018-animations-alive-status-bar/`
**Prerequisites**: `plan.md` (required), `spec.md` (required), `research.md`, `data-model.md`, `quickstart.md`

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: Which user story this task belongs to (`[US1]`, `[US2]`, `[US3]`, `[US4]`)
- Every task includes exact file paths and references `data-model.md` entities where applicable.

---

## Phase 1: Foundational (Pure Animation & Theme Primitives)

**Purpose**: Core TEA animation state, adaptive cadence predicate, and semantic key-hint theme styles needed across all user stories.

- [X] T001 Add `AnimationState` (`AnimationState.tick`, `AnimationState.action_pulse_ticks`, `AnimationState.active_action_label` per `data-model.md`) and `AppState::is_animation_active()` / `AppState::has_active_operation()` helpers in `src/app/state.rs`
- [X] T002 [P] Add `Action::ForceQuit` (per `data-model.md`) in `src/app/action.rs`
- [X] T003 [P] Add semantic modal key-hint style helpers (`key_hint_primary_style`, `key_hint_destructive_style`, `key_hint_cancel_style`, `key_hint_nav_style`) in `src/ui/theme.rs` using existing dark/light theme tokens

**Checkpoint**: Pure animation state, `Action::ForceQuit`, and semantic key-hint theme styles compile cleanly.

---

## Phase 2: User Story 2 - Subtle, High-Performance TUI Animations & Non-Blocking Modals (Priority: P1)

**Goal**: Drive adaptive 200ms idle / 80ms active tick cadence in the main loop and ensure `Action::Tick` advances animations, spinners, and action pulses without ever being blocked by any open modal.

**Independent Test**: Unit tests verify `Action::Tick` advances `AnimationState.tick` and decrements `AnimationState.action_pulse_ticks` while every `ModalState` variant is open, and `is_animation_active()` switches cadence appropriately.

- [X] T004 [US2] Update `Action::Tick` in `src/app/update.rs` to always advance `AnimationState.tick`, decrement `AnimationState.action_pulse_ticks`, clear expired `AnimationState.active_action_label`, and advance spinner ticks regardless of `state.modal`
- [X] T005 [US2] Trigger brief action pulses (`AnimationState.action_pulse_ticks` and `AnimationState.active_action_label`) on interactive user actions (sort, filter, theme switch, stage reorder, sync start, push start) in `src/app/update.rs`
- [X] T006 [US2] Update the event loop in `src/main.rs` to compute adaptive `tick_rate` (`80ms` when `state.is_animation_active()`, `200ms` when idle) and bound `event::poll` timeout so background ticks, spinners, and status bar animations never freeze when any modal is open
- [X] T007 [US2] Add unit tests in `src/app/update.rs` verifying `Action::Tick` advances animations/spinners while modals (e.g., `ConfirmPush`, `PushInProgress`, `ConfirmQuit`, `Help`) are open and `is_animation_active()` transitions cleanly between active and idle

**Checkpoint**: Adaptive 200ms/80ms cadence and non-blocking modal ticks verified by unit tests.

---

## Phase 3: User Story 1 - Redesigned Alive Top Status Bar (Priority: P1)

**Goal**: Redesign the top status bar as the most visually alive UI element with a shimmering star motif, live state pill (braille spinner/progress + action pulse), and subtle sweeping highlight/constellation wave across available empty space using `ThemePalette::animation_accent` with zero unnecessary per-frame allocations.

**Independent Test**: Unit tests render `src/ui/header.rs` across idle, syncing, pushing, action-pulse, narrow (60 cols), and wide (120 cols) terminals and across all 4 built-in themes.

- [X] T008 [US1] Implement static `&'static [&'static str]` frame tables and pure helpers for the shimmering star motif, braille spinner live state pill, and sweeping highlight/constellation wave in `src/ui/header.rs`
- [X] T009 [US1] Redesign `header::render` in `src/ui/header.rs` to compose the 3-zone alive status bar (Left: shimmering star + `gh-starry` + `@user`; Center: live state pill + sweeping constellation wave across remaining space; Right: responsive rate limit) using `ThemePalette::animation_accent` and semantic tokens
- [X] T010 [US1] Add unit tests in `src/ui/header.rs` covering idle shimmer progression, active sync/push live pill, action-pulse display, narrow/wide terminal widths (60–140 cols), and all 4 dark/light themes

**Checkpoint**: Alive top status bar renders smoothly across all states, widths, and themes.

---

## Phase 4: User Story 3 - Unified Modal Look-and-Feel (Priority: P2)

**Goal**: Audit and standardize every modal across the app using shared modal chrome, a subtle `─` top footer divider, adaptive single-line-to-multi-line footer layout, and bracketed keycaps (`[Enter]`, `[Esc]`) with semantic key-hint colors.

**Independent Test**: Unit tests verify `render_modal_footer` single-line vs. wrapped multi-line layout, `─` divider, semantic keycap colors, and render every modal variant cleanly at narrow and wide terminal sizes.

- [X] T011 [US3] Implement shared `KeyHintKind`, `ModalKeyHint`, `render_modal_footer` (with `─` top divider, bracketed `[Key]` keycaps, semantic colors, and adaptive single-line/multi-line wrapping per `data-model.md`), and shared modal frame helper in `src/ui/modal/mod.rs`
- [X] T012 [US3] Migrate `ConfirmDeleteList`, `ConfirmPush`, `ConfirmQuit`, `SortPicker`, and `PushInProgress` in `src/ui/modal/mod.rs` to the shared modal chrome and `render_modal_footer`
- [X] T013 [P] [US3] Migrate `AccountAuth`, `ListForm`, `ManageLists`, and `Export` in `src/ui/modal/forms.rs` to the shared modal chrome and `render_modal_footer`
- [X] T014 [P] [US3] Migrate `ListDetail` and `RepoDetail` in `src/ui/modal/details.rs` to the shared modal chrome and `render_modal_footer`
- [X] T015 [P] [US3] Migrate `Help` in `src/ui/modal/help.rs` and `ThemePicker` in `src/ui/modal/theme_picker.rs` to the shared modal chrome and `render_modal_footer`
- [X] T016 [US3] Add unit tests in `src/ui/modal/mod.rs` verifying `render_modal_footer` single-line vs. wrapped multi-line layout, semantic key-hint styles, and consistent rendering of all modal variants across dark/light themes

**Checkpoint**: 100% of modals use shared chrome, `─` divider, bracketed keycaps, and adaptive semantic footers.

---

## Phase 5: User Story 4 - Quit Confirmation with Panic-Exit Escape Hatch (Priority: P2)

**Goal**: Trigger `ConfirmQuit` on `q` only when unsaved/staged changes or active sync/push exist (otherwise quit immediately), and support immediate panic-exit via a second `q` while `ConfirmQuit` is open or `Ctrl+C` at any time.

**Independent Test**: Unit tests verify `q` quits immediately when clean/idle, opens `ConfirmQuit` when dirty or syncing/pushing, cancels on `Esc`/`n`, confirms on `Enter`/`y`, and panic-exits immediately on second `q` or `Ctrl+C`.

- [X] T017 [US4] Extend `ModalState::ConfirmQuit` (`ConfirmQuit.dirty_count`, `ConfirmQuit.active_sync`, `ConfirmQuit.active_push` per `data-model.md`) in `src/app/state.rs`
- [X] T018 [US4] Update `Action::Quit` and handle `Action::ForceQuit` in `src/app/update.rs` and `src/app/modal_update.rs` so `q` exits immediately when clean & idle, opens `ConfirmQuit` when dirty or syncing/pushing, and `ForceQuit` always sets `state.should_quit = true`
- [X] T019 [US4] Update `src/input.rs` so `Ctrl+C` always maps to `Action::ForceQuit` (even with any modal open) and pressing `q` while `ModalState::ConfirmQuit` is open maps to `Action::ForceQuit` (while `Enter`/`y` confirm and `Esc`/`n` cancel)
- [X] T020 [US4] Update `ConfirmQuit` rendering in `src/ui/modal/mod.rs` to clearly explain staged changes and/or active sync/push and show a single destructive prompt `[Enter/y/q] Quit` alongside `[Esc/n] Stay` (with `Ctrl+C` as an always-available silent panic-exit) using the shared footer
- [X] T021 [US4] Add unit tests in `src/input.rs` and `src/app/update.rs` covering clean immediate quit, dirty/active `ConfirmQuit` trigger, cancel, confirm, double-`q` panic-exit, and `Ctrl+C` panic-exit from any modal

**Checkpoint**: Quit confirmation and panic-exit escape hatch work deterministically across all states.

---

## Phase 6: Polish & Mandatory Quality Gates

**Purpose**: Verify formatting, strict pedantic lints, full test suite, and zero unused dependencies.

- [X] T022 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete` and fix any warnings or regressions

---

## Dependencies & Execution Order

- **Phase 1 (Foundational)**: Must complete first (T001–T003; T002 and T003 can run in parallel).
- **Phase 2 (US2 — Non-Blocking Ticks & Adaptive Cadence)** and **Phase 3 (US1 — Alive Status Bar)**: Depend on Phase 1; US1 and US2 can proceed sequentially or in parallel once T001 lands.
- **Phase 4 (US3 — Unified Modals)**: Depends on T003; once T011 lands, T012/T013/T014/T015 can run in parallel.
- **Phase 5 (US4 — Quit Confirmation & Panic Exit)**: Depends on T001, T002, and T011.
- **Phase 6 (Polish & Gates)**: Runs after all user stories complete.

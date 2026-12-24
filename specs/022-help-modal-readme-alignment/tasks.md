# Tasks: Help Modal & README Alignment

**Input**: Design documents from `specs/022-help-modal-readme-alignment/`
**Prerequisites**: `plan.md` (required), `spec.md` (required), `research.md`, `data-model.md`, `quickstart.md`

## Phase 1: Foundational (Shared Key Notation)

**Purpose**: Update the shared OS-aware reorder key helper before updating the Help modal and tests.

- [X] T001 Update `format_reorder_help_keys()` in `src/ui/theme.rs` to return `"Opt+↑/↓"` on macOS and `"Alt+↑/↓"` on Linux/Windows, and update its unit test `platform_reorder_hints_use_opt_on_macos_and_alt_elsewhere` in `src/ui/theme.rs` (FR-006).

---

## Phase 2: User Story 1 — Mirror README Keybindings Structure in the In-App Help Modal (Priority: P1)  MVP

**Goal**: Align section titles, ordering, compact row grouping, Unicode arrow notation, and the case-insensitivity note in `src/ui/modal/help.rs` with `README.md`.

**Independent Test**: Render the Help modal and verify all 5 canonical section titles (`Navigation`, `Mouse`, `Star Lists`, `Sort & Order`, `Utilities`), the case-insensitivity note, compact resize row `[ / ] · { / } · |`, and Unicode arrow notation (`j/k, ↑/↓`, `Tab, h/l, ←/→`, `Opt+↑/↓` / `Alt+↑/↓`).

- [X] T002 [US1] Update `HELP_SECTIONS` in `src/ui/modal/help.rs` (`HelpSection.title`, `HelpEntry.keys`, `HelpEntry.description` per `data-model.md`): rename `Sorting & Order` to `Sort & Order`, combine `[ / ]`, `{ / }`, `|` into one compact row (`[ / ] · { / } · |`), switch to Unicode arrows (`j/k, ↑/↓`, `Tab, h/l, ←/→`), and align `/ · Esc` wording with `README.md` (FR-001, FR-003, FR-005, FR-006).
- [X] T003 [US1] Add the concise muted case-insensitivity intro line (`Single-letter shortcuts are case-insensitive.`) followed by a blank separator line at the top of the Help modal body in `src/ui/modal/help.rs`, keeping its width <= max row width (FR-002).

---

## Phase 3: User Story 2 — Zero Drift Between Codebase, Help Modal, and README (Priority: P1)

**Goal**: Reconcile `README.md` against `src/input.rs` so code, Help modal, and `README.md` have zero drift.

**Independent Test**: Cross-check every normal-mode keybinding and mouse interaction in `src/input.rs` against `README.md` and `src/ui/modal/help.rs`.

- [X] T004 [P] [US2] Update the `## Keybindings` table in `README.md` to include `←`/`→` alongside `h`/`l` for pane focus (`Tab`, `h`/`l`, `←`/`→`) and verify every other keybinding and mouse row matches `src/input.rs` and `src/ui/modal/help.rs` with zero drift (FR-004, FR-006).

---

## Phase 4: User Story 3 — Single Compact Column & Scrollable Layout (Priority: P2)

**Goal**: Keep `build_help_lines(palette)` as a clean single compact column with balanced line widths and vertical scrolling via `render_scrollable_modal_with_hints` on shorter terminals.

- [X] T005 [US3] Keep `build_help_lines(palette: &ThemePalette)` in `src/ui/modal/help.rs` as a single compact column with balanced line widths and zero unnecessary comments (FR-005, FR-007).
- [X] T006 [US3] Keep `render_help_modal` in `src/ui/modal/help.rs` and `active_modal_geometry` in `src/ui/modal/mod.rs` calling `help::build_help_lines(palette)` identically so mouse hit-testing stays synchronized at all viewport sizes (FR-005, FR-007).

---

## Phase 5: Tests & Mandatory Quality Gates

**Purpose**: Add comprehensive unit/render tests and verify all four constitution quality gates.

- [X] T007 Add/update unit and `TestBackend` render tests in `src/ui/modal/help.rs` and `src/ui/modal/mod.rs` covering: all 5 canonical section titles in order, case-insensitivity note, Unicode arrow & OS-aware reorder keys, compact resize row, two-column wide viewport (`140×24`, no scroll), single-column narrow/compact viewports (`80×24`, `80×20`, scroll clamping), and `LayoutHitMap` consistency (FR-008, SC-001–SC-003).
- [X] T008 Run all four mandatory quality gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) and confirm zero warnings or failures (SC-004).

---

## Dependencies & Execution Order

- **T001** (Phase 1) → prerequisite for **T002** (`src/ui/modal/help.rs` uses `theme::reorder_help_keys()`).
- **T002** → **T003** → **T005** → **T006** (sequential in `src/ui/modal/help.rs` and `src/ui/modal/mod.rs`).
- **T004** (`README.md`) is `[P]` and can run in parallel with T001–T006.
- **T007** depends on T001–T006; **T008** runs last.

## MVP Scope

Phase 1 + Phase 2 + Phase 3 (T001–T004) delivers 100% content parity between `src/input.rs`, `src/ui/modal/help.rs`, and `README.md`; Phase 4 (T005–T006) adds the adaptive two-column / single-column layout; Phase 5 (T007–T008) locks it in with tests and quality gates.

# Feature Specification: Help Modal & README Alignment

**Feature Branch**: `feat/help-modal-readme-alignment`
**Created**: 2026-12-24
**Status**: Draft
**Input**: User description: "Align in-app Help modal contents with README Help section. 1. Review the Help / keybindings / mouse sections in README.md and update the in-app Help modal so its structure, grouping, and keybinding/mouse coverage closely mirror the README while remaining scannable and uncluttered inside the terminal viewport. 2. Verify every documented keybinding and mouse interaction against the actual codebase (src/input.rs, src/app/update.rs, src/app/modal_update.rs, src/ui/modal/) so there is zero drift between code, Help modal, and README. 3. Leave any layout or scrolling trade-offs for smaller terminal heights to clarify so the user can weigh in."

## Clarifications

### Session 2026-12-24

- Q: How should the Help modal handle layout density and scrolling on smaller terminal heights (e.g., 80×24)? → A: Option A (refined after user review): keep a single compact column mirroring `README.md` (`[ / ] · { / } · |` on one row, identical section titles & ordering) with vertical scrolling for shorter terminals, and keep the case-insensitivity intro line concise (`Single-letter shortcuts are case-insensitive.`) so its width stays balanced with the keybinding rows below.
- Q: Which key notation style should the Help modal use for arrow and modifier keys? → A: Option A — Unicode arrows (`↑`/`↓`, `←`/`→`) with OS-aware modifier (`Opt+↑/↓` on macOS, `Alt+↑/↓` on Linux/Windows), e.g., `j/k, ↑/↓`, `Tab, h/l, ←/→`, and `Opt+↑/↓` / `Alt+↑/↓`.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Mirror README Keybindings Structure in the In-App Help Modal (Priority: P1)

As a `gh-starry` user pressing `?` inside the TUI, I want the in-app Help modal to mirror the section titles, grouping, keybindings, mouse interactions, and case-insensitivity note from the `README.md` Keybindings section so that learning shortcuts from the README transfers 1:1 to the in-app reference.

**Why this priority**: The Help modal is the primary in-app discoverability surface. Drift between `README.md` and the Help modal erodes trust and forces users to switch back to the README.

**Independent Test**: Open the Help modal (`?`), compare every section heading, keybinding entry, mouse entry, and introductory/footer note against `README.md`, and verify 1:1 alignment.

**Acceptance Scenarios**:

1. **Given** the user is in normal mode, **When** they press `?`, **Then** the Help modal displays the five canonical sections in the exact README order: `Navigation`, `Mouse`, `Star Lists`, `Sort & Order`, and `Utilities`.
2. **Given** the Help modal is open, **When** the user reads the modal contents, **Then** every keybinding and mouse interaction documented in `README.md` appears under the matching section with consistent terminology (including the case-insensitivity note for single-letter shortcuts).
3. **Given** the Help modal is open on a standard terminal viewport (e.g., 80×24 or 100×30), **When** the user scans the modal, **Then** keys and descriptions are cleanly aligned in two columns without truncation or visual clutter.

---

### User Story 2 - Zero Drift Between Codebase, Help Modal, and README (Priority: P1)

As a maintainer and user of `gh-starry`, I want every keybinding and mouse interaction documented in both the Help modal and `README.md` to be verified against the actual input handlers so that no undocumented, mislabeled, or phantom shortcuts exist.

**Why this priority**: Documentation that disagrees with actual input handling causes user frustration and bug reports.

**Independent Test**: Cross-check every normal-mode keybinding and mouse interaction in `src/input.rs` against both the Help modal and `README.md`; verify automated tests assert keybinding/section coverage.

**Acceptance Scenarios**:

1. **Given** the actual normal-mode keybindings in `src/input.rs`, **When** audited against `README.md` and the Help modal, **Then** every documented keybinding works as described and any previously omitted active bindings (such as `←`/`→` alongside `h`/`l` for pane focus, or backdrop click to dismiss non-destructive modals) are either accurately represented or intentionally scoped consistently across both surfaces.
2. **Given** the actual mouse interactions in `src/input.rs`, **When** audited against `README.md` and the Help modal, **Then** both surfaces accurately describe click-to-focus/select, wheel scrolling in panes/modals, backdrop click dismissal (if included), and native terminal text selection (`Shift`/`Opt` + Drag).
3. **Given** the Help modal is open, **When** the user uses any supported modal navigation or close key (`j`/`k`, `↑`/`↓`, `PgUp`/`PgDn`, `^u`/`^d`, mouse wheel, `?`, `Esc`, `q`, or backdrop click), **Then** the modal scrolls or closes smoothly without error.

---

### User Story 3 - Scannable Layout & Graceful Behavior on Smaller Terminal Heights (Priority: P2)

As a user working in a compact terminal split (e.g., 80×24 or shorter), I want the Help modal to remain readable, scannable, and easy to navigate without awkward clipping or hidden content.

**Why this priority**: Many developers run TUIs inside tmux panes or IDE integrated terminals where vertical height is constrained.

**Independent Test**: Render the Help modal at multiple terminal sizes (e.g., 80×20, 80×24, 100×30, 120×40) and verify layout, column alignment, scrollability, and scroll-position affordances.

**Acceptance Scenarios**:

1. **Given** a terminal height smaller than the total Help content height, **When** the Help modal is open, **Then** the content scrolls cleanly via keyboard (`j`/`k`, `↑`/`↓`, `PgUp`/`PgDn`, `^u`/`^d`) and mouse wheel, and the user can tell that more content exists below/above.
2. **Given** a terminal height large enough to fit all Help content, **When** the Help modal is open, **Then** all sections are visible without unnecessary scrolling.

---

### Edge Cases

- **Very small terminal (e.g., 80×16 or narrower than 60 columns)**: Modal must not panic, wrap into unreadable gibberish, or clip the footer hints; scroll clamping must prevent scrolling past the end of the content.
- **OS-specific modifier labels**: macOS uses `Opt` while Linux/Windows use `Alt` for repo reordering; the Help modal and README should remain consistent and clear across platforms.
- **Existing Help modal scroll tests**: Existing unit/render tests that open `ModalState::Help` and test scrolling must continue to pass or be updated cleanly to reflect the aligned content.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The in-app Help modal MUST present the exact five sections in the same order and with the exact titles as `README.md`: `Navigation`, `Mouse`, `Star Lists`, `Sort & Order`, and `Utilities` (fixing the current `Sorting & Order` vs `Sort & Order` drift).
- **FR-002**: The in-app Help modal MUST include a concise case-insensitivity note (`Single-letter shortcuts are case-insensitive.`) whose display width does not exceed the keybinding rows below.
- **FR-003**: Every keybinding and mouse interaction listed in `README.md` MUST be present in the Help modal under the same section with aligned, consistent wording.
- **FR-004**: Every keybinding and mouse interaction documented in `README.md` and the Help modal MUST be verified against `src/input.rs`, `src/app/update.rs`, and `src/app/modal_update.rs`. Any factual discrepancy discovered in `README.md` (e.g., `←`/`→` for pane focus) MUST be reconciled so code, Help modal, and `README.md` have zero drift.
- **FR-005**: The Help modal MUST render in a single compact column using the README-aligned row grouping (combining `[ / ] · { / } · |` onto a single row, preserving exact section titles and ordering from `README.md`), with vertical scrolling (keyboard and mouse wheel) and scroll clamping on shorter terminals.
- **FR-006**: The Help modal MUST use compact Unicode arrow notation (`↑`/`↓`, `←`/`→`) with an OS-aware modifier for repo reordering (`Opt+↑/↓` on macOS, `Alt+↑/↓` on Linux/Windows), e.g. `j/k, ↑/↓`, `Tab, h/l, ←/→`, and `Opt+↑/↓` / `Alt+↑/↓`. `README.md` MUST likewise document `←`/`→` alongside `h`/`l` (and remain consistent with `Opt`/`Alt` + `↑`/`↓`).
- **FR-007**: The Help modal MUST remain strictly read-only, pure-rendering (driven solely by `AppState` and `ThemePalette`), and panic-free across all terminal dimensions.
- **FR-008**: Automated unit tests MUST verify that the Help modal renders all five canonical sections, includes all documented shortcuts and the case-insensitivity note, and handles scrolling cleanly at compact terminal heights.

### Key Entities *(include if feature involves data)*

- **HelpSection / HelpEntry**: Static declarative definitions of Help modal sections (`title`) and keybinding rows (`keys`, `description`) rendered into styled `Line`s.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of sections (5/5) and keybinding/mouse entries in `README.md` are mirrored in the in-app Help modal with zero title or wording drift.
- **SC-002**: 100% of documented keybindings and mouse interactions in both `README.md` and the Help modal are verified against `src/input.rs` with zero phantom or mislabeled bindings.
- **SC-003**: The Help modal renders cleanly without panics, truncation of key columns, or broken scroll clamping across compact (80×20, 80×24) and standard (100×30, 120×40) viewports.
- **SC-004**: All four mandatory quality gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) pass with zero warnings or regressions.

## Assumptions

- `README.md` (`## Keybindings`) is the canonical structure and wording reference, subject to factual verification against `src/input.rs`.
- No new keybindings or mouse behaviors are being invented in this feature; this is strictly an alignment and accuracy pass across the Help modal and `README.md`.
- The existing `render_scrollable_modal_with_hints` modal container remains the rendering primitive unless clarification selects a different layout.

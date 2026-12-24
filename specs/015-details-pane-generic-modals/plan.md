# Implementation Plan: Repo Details Pane Resizing, Restored Modal Topics, and Generic Modal Behavior

**Branch**: `refactor/details-pane-and-generic-modals` | **Date**: 2026-12-22 | **Spec**: [spec.md](spec.md)  
**Input**: Feature specification from `specs/015-details-pane-generic-modals/spec.md`

## Summary

Move interactive vertical resizing from the Repo Details Modal to the always-visible bottom Repo Details Pane (`{` / `}` to shrink/grow, `|` to reset both sidebar width and bottom pane height), trim the bottom pane to show only non-redundant details (Star List memberships and wrapped full description), restore GitHub topics in the Repo Details Modal, and unify modal rendering/behavior under a generic modal frame helper without bespoke modal resizing.

## Technical Context

**Language/Version**: Rust 2024 edition (`cargo`, `clippy::pedantic`, denied `unwrap_used`/`expect_used` in non-test code)  
**Primary Dependencies**: `ratatui`, `crossterm`, `tokio`, `serde` (no new dependencies)  
**Storage**: In-memory session state only (`AppState`), per Constitution Principle II  
**Testing**: `cargo nextest run` (unit tests for `AppState`/`update()` transitions + `ratatui::backend::TestBackend` rendering tests)  
**Target Platform**: Cross-platform terminal (macOS / Linux / Windows) as `gh-starry` / `gh starry`  
**Project Type**: Single-binary Rust TUI following Elm-style TEA (`State -> Action -> update() -> view()`)  
**Performance Goals**: Instant differential re-render on keypress; zero allocations on hot path beyond normal frame rendering  
**Constraints**: Zero panics on small terminals (clamped down to `40x12` in unit tests and `MIN_TERMINAL_WIDTH`/`MIN_TERMINAL_HEIGHT` guard in root render); all 4 Constitution quality gates MUST pass  
**Scale/Scope**: Localized refactor across `src/app/` (`state.rs`, `action.rs`, `update.rs`, `modal_update.rs`), `src/ui/` (`mod.rs`, `detail_pane.rs`, `modal/mod.rs`, `modal/details.rs`, `modal/help.rs`), and `src/main.rs`

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Idiomatic, Panic-Free Rust**: PASS — All new layout math uses `saturating_add`/`saturating_sub`/`clamp` and `u16::try_from(...).unwrap_or(...)`; zero `unwrap()`/`expect()` in non-test code.
- **II. Lean Footprint & Single Source of Truth**: PASS — Zero new crates, zero local disk persistence; `detail_pane_height` lives in `AppState` for the current session.
- **III. Elm-Style Testable Architecture (TEA)**: PASS — Pane resize actions (`ResizeDetailPaneShrink`, `ResizeDetailPaneGrow`, `ResetPaneSizes`) are pure `update()` transitions; modal sizing and pane height clamping are pure functions testable without a TTY.
- **IV. Safe, Transparent GitHub Mutations**: PASS — No GitHub API or mutation behavior changes.
- **V. Mandatory Quality Gates**: PASS — Plan explicitly requires `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete`.

## Project Structure

### Documentation (this feature)

```text
specs/015-details-pane-generic-modals/
├── plan.md              # This file
├── research.md          # Phase 0 design decisions
├── data-model.md        # State, action, and modal frame data model
├── quickstart.md        # Validation & test scenarios
├── checklists/
│   └── requirements.md  # Spec quality checklist
└── tasks.md             # Phase 2 task breakdown
```

### Source Code (repository root)

```text
src/
├── main.rs              # Keybinding wiring ({ / } / 0 in workspace; remove modal resize keys)
├── app/
│   ├── action.rs        # Replace ResizeModal* actions with ResizeDetailPane* actions
│   ├── state.rs         # Replace repo_detail_*_pct with detail_pane_height + bounds
│   ├── update.rs        # Pure resize handlers + page-size calculation with dynamic pane height
│   └── modal_update.rs  # Simplify ModalState::RepoDetail (remove width/height fields)
└── ui/
    ├── mod.rs           # Dynamic bottom pane height clamping & compute_pane_page_sizes()
    ├── detail_pane.rs   # Non-redundant content (Lists + wrapped description) filling dynamic height
    └── modal/
        ├── mod.rs       # Unified generic modal helper (frame, centering, scroll, footer)
        ├── details.rs   # Restore topics in Repo Details Modal; use generic modal helper
        └── help.rs      # Update Help modal keybindings; use generic modal helper
```

**Structure Decision**: Purely within the existing TEA module boundaries (`src/app/`, `src/ui/`, `src/main.rs`). No new crates or top-level modules needed.

## Complexity Tracking

No constitution violations; complexity is reduced overall by deleting bespoke modal resize state and consolidating modal rendering.

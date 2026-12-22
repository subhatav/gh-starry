# Implementation Plan: Redesigned Help Modal and Responsive Bottom Keybinding Ribbon

**Branch**: `fix/help-modal-and-responsive-ribbon` | **Date**: 2026-12-21 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `/specs/013-help-modal-responsive-ribbon/spec.md`

## Summary

Redesign the Help modal (`src/ui/modal.rs`, `src/ui/theme.rs`) to render structured sections with dynamically computed, Unicode-aware two-column alignment, a clean title without the redundant `gh-starry` prefix, and updated `sidebar` wording. Simultaneously refactor the bottom keybinding ribbon (`src/ui/detail_pane.rs`) from static flat `Line` builders into a width-aware, priority-ordered `RibbonItem` layout engine that dynamically fits available terminal width (`area.width`), preserves high-priority actions and `[?] Help` on narrow screens, and eliminates mid-word clipping at every terminal size.

## Technical Context

**Language/Version**: Rust (Edition 2024, MSRV per `Cargo.toml`)
**Primary Dependencies**: `ratatui`, `crossterm` (zero new crates)
**Storage**: N/A (pure in-memory TUI view layer)
**Testing**: `cargo nextest run` (deterministic unit tests using `ratatui::backend::TestBackend` and pure helper assertions)
**Target Platform**: macOS, Linux, Windows terminals
**Project Type**: Pure TUI (`gh-starry` / `gh starry`)
**Performance Goals**: Zero unnecessary allocations/clones in `view()`, O(n) single-pass layout computation per frame over ~15–20 static shortcut entries
**Constraints**: Elm-style TEA (`State -> Action -> pure update() -> view()`), `clippy::pedantic`, `unwrap_used` and `expect_used` denied in non-test code, zero new crate dependencies
**Scale/Scope**: 3 UI modules (`src/ui/modal.rs`, `src/ui/detail_pane.rs`, `src/ui/theme.rs`)

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Idiomatic, Panic-Free Rust**: PASS — Pure layout helpers use `saturating_sub`, `usize::from`, and checked arithmetic; zero `unwrap()`/`expect()` in non-test code.
- **II. Lean Footprint & Single Source of Truth**: PASS — Zero new crates added; uses `ratatui::text::Span::width()` for Unicode display width measurement.
- **III. Elm-Style Testable Architecture (TEA)**: PASS — Both Help modal line generation and responsive ribbon line generation are pure functions of static definitions + `RibbonContext` + `width: u16`, 100% unit-testable without a real TTY or network.
- **IV. Safe, Transparent GitHub Mutations**: PASS — No GitHub API calls or mutations are touched.
- **V. Mandatory Quality Gates (NON-NEGOTIABLE)**: PASS — All four gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) will be verified.

## Project Structure

### Documentation (this feature)

```text
specs/013-help-modal-responsive-ribbon/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
└── tasks.md             # Phase 2 output (/speckit-tasks)
```

### Source Code (repository root)

```text
src/
└── ui/
    ├── theme.rs         # Platform reorder keybinding helpers (keys-only helper for Help modal)
    ├── modal.rs         # Structured HelpSection/HelpEntry data, dynamic column-width alignment, clean title & sidebar wording
    └── detail_pane.rs   # Priority-ordered RibbonItem definitions, width-aware build_ribbon_line(ctx, width), unit tests
```

**Structure Decision**: All changes stay strictly within the existing `src/ui/` view layer, preserving module boundaries and Elm TEA separation.

## Complexity Tracking

No constitution violations or new dependencies.

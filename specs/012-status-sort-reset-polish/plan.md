# Implementation Plan: Unified Status Messaging, Explicit Sort/Reverse Feedback, and Reset Action Rename

**Branch**: `feat/status-sort-and-reset-polish` | **Date**: 2026-12-21 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `specs/012-status-sort-reset-polish/spec.md`

## Summary

Unify all header status/toast messages under a single modern visual and formatting convention (no `[...]` wrappers, no trailing periods, consistent semantic glyphs/colors), track and display explicit per-list active sort/order state at all times (with explicit reversed labels on Reverse), and rename the staged-order "Undo" action to **Reset** bound to `z` across the keymap, action ribbon, Help modal, status messages, and docs.

## Technical Context

**Language/Version**: Rust (Edition 2024, `clippy::pedantic`, `unwrap_used`/`expect_used` denied in non-test code)
**Primary Dependencies**: `ratatui`, `crossterm`, `tokio`, `serde` (no new crates)
**Storage**: Pure in-memory TEA `AppState` (GitHub.com remains single source of truth; no local DB)
**Testing**: `cargo nextest run` (unit & integration tests, headless `TestBackend` rendering tests)
**Target Platform**: Cross-platform terminal TUI (macOS / Linux / Windows)
**Project Type**: Single binary Rust TUI (`gh-starry`)
**Performance Goals**: Zero unnecessary allocations/clones in `view()`; pure `update()` transitions
**Constraints**: Elm-style TEA (`State -> Action -> pure update() -> view()`); strict `clippy::pedantic`; mandatory 4 quality gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`)
**Scale/Scope**: Touches `src/domain/sort.rs`, `src/app/{action,state,update,modal_update}.rs`, `src/ui/{header,repos_pane,detail_pane,modal}.rs`, `src/main.rs`, and `README.md`

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Idiomatic, Panic-Free Rust**: PASS — No `unwrap()`/`expect()` in prod code; `clippy::pedantic` clean; pure helper functions.
- **II. Lean Footprint & Single Source of Truth**: PASS — Zero new crates; all sort/order state is transient in-memory `AppState` and resets on push/sync/reset.
- **III. Elm-Style Testable Architecture (TEA)**: PASS — `ListOrderState` and `SortMode::reversed_label` live in `src/domain/sort.rs`; state transitions in `src/app/{update,modal_update}.rs`; pure formatting/rendering in `src/ui/{header,repos_pane,detail_pane,modal}.rs`.
- **IV. Safe, Transparent GitHub Mutations**: PASS — No mutation behavior changes; Reset discards staged order in memory without API calls.
- **V. Mandatory Quality Gates**: PASS — All 4 gates (`fmt`, `clippy`, `nextest`, `machete`) required before completion.

## Project Structure

### Documentation (this feature)

```text
specs/012-status-sort-reset-polish/
├── plan.md              # This file
├── research.md          # Phase 0 design decisions
├── data-model.md        # Phase 1 domain & state model
├── quickstart.md        # Phase 1 validation guide
└── tasks.md             # Phase 2 task breakdown
```

### Source Code (repository root)

```text
src/
├── domain/
│   ├── mod.rs           # Re-export ListOrderState
│   └── sort.rs          # SortMode::reversed_label(), ListOrderState enum + display_label() + reversed()
├── app/
│   ├── action.rs        # Rename Action::UndoOrder -> Action::ResetOrder
│   ├── state.rs         # Toast normalization, list_orders: HashMap<String, ListOrderState>, active_order_label()
│   ├── update.rs        # Handle Action::ResetOrder, update list_orders on reverse/manual-move/reset/sync/push, normalize status strings
│   └── modal_update.rs  # Update list_orders on Sort Picker confirm, normalize status strings
├── ui/
│   ├── header.rs        # Single unified format_status_line() helper (no [] brackets, semantic glyphs)
│   ├── repos_pane.rs    # Render persistent active sort/order label in pane title bar
│   ├── detail_pane.rs   # Update ribbon hints: [u] Undo -> [z] Reset
│   └── modal.rs         # Update Help modal keybinding/label: z / p Reset staged order / Push order
└── main.rs              # Bind KeyCode::Char('z') -> Action::ResetOrder (replacing 'u')
README.md                # Update keybinding table: z -> Reset staged order
```

**Structure Decision**: Existing modular TEA layout (`domain/`, `app/`, `ui/`, `main.rs`) requires no new modules or crates.

## Complexity Tracking

No constitution violations or exceptions.

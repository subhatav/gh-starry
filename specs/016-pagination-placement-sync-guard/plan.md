# Implementation Plan: Right-Pane Pagination Placement & Sync Mutation Guard

**Branch**: `fix/pagination-placement-and-sync-guard` | **Date**: 2026-12-22 | **Spec**: [spec.md](spec.md)  
**Input**: Feature specification from `specs/016-pagination-placement-sync-guard/spec.md`

## Summary

Move the repositories (right) pane pagination indicator from the top-right border to the bottom-right border with width-aware spacing against bottom-left status badges, and enforce a comprehensive two-state sync UX & mutation guard (`SyncStatus::Loading`):
1. **First-load sync** (`SyncStatus::Loading` with `lists.is_empty() && repos.is_empty()`): render a centered Sync modal/overlay via the shared generic modal frame (`src/ui/modal/mod.rs`), keep background panes (`Lists`, `Repos`, `Details`) quiet/blank with no empty-state prompts or duplicated `"Syncing..."` text, and keep `q` / `Ctrl+C` responsive.
2. **Manual refresh** (`SyncStatus::Loading` with data already loaded): no modal covering the panes, sync status only in the top header bar, `RibbonContext::Syncing` hiding mutation hints in the bottom keybinding ribbon, and a pure mutation guard in `src/app/update.rs` blocking all mutating actions and mutation modal confirmations with `Toast::info("Sync in progress — mutations are disabled until sync finishes")`.

## Technical Context

**Language/Version**: Rust (edition 2024, stable toolchain)  
**Primary Dependencies**: `ratatui`, `crossterm`, `tokio`, `reqwest`, `serde`, `serde_json`, `thiserror`, `anyhow` (no new dependencies)  
**Storage**: None (GitHub.com is single source of truth; in-memory `AppState` only)  
**Testing**: `cargo nextest run` (pure unit tests for `update()` and `ratatui::backend::TestBackend` rendering tests)  
**Target Platform**: Cross-platform terminal (macOS, Linux, Windows)  
**Project Type**: Pure TUI CLI extension (`gh starry`)  
**Performance Goals**: Zero perceptible frame latency; pure O(1) width calculations and O(1) sync guard checks  
**Constraints**: Strict `clippy::pedantic`, denied `unwrap_used`/`expect_used` in non-test code, `cargo fmt --check`, `cargo machete`  
**Scale/Scope**: 4 source modules (`src/app/update.rs`, `src/ui/repos_pane.rs`, `src/ui/lists_pane.rs`, `src/ui/detail_pane.rs`) + existing tests in `src/ui/mod.rs`

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Idiomatic, Panic-Free Rust**: PASS — All width math uses `saturating_sub`, no `unwrap`/`expect` in production code, `clippy::pedantic` clean.
- **II. Lean Footprint & Single Source of Truth**: PASS — Zero new crates, zero local persistence, pure TUI.
- **III. Elm-Style Testable Architecture (TEA)**: PASS — Mutation guard lives purely in `src/app/update.rs` (`(State, Action) -> (State, Vec<Effect>)`); UI placement, empty-state placeholder, and `RibbonContext::Syncing` are pure projections of `AppState`.
- **IV. Safe, Transparent GitHub Mutations**: PASS — Strengthens mutation safety by preventing any local reorder staging or remote GraphQL mutation from starting while `SyncStatus::Loading` is active.
- **V. Mandatory Quality Gates**: PASS — Plan enforces `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete`.

## Project Structure

### Documentation (this feature)

```text
specs/016-pagination-placement-sync-guard/
├── plan.md              # This file
├── research.md          # Phase 0 design decisions
├── data-model.md        # State & view-model transitions
├── quickstart.md        # End-to-end validation guide
├── checklists/
│   └── requirements.md  # Spec quality checklist
└── tasks.md             # Phase 2 task breakdown
```

### Source Code (repository root)

```text
src/
├── app/
│   ├── state.rs         # Helper `is_first_load_syncing()` (`sync_status == Loading && lists.is_empty() && repos.is_empty()`)
│   └── update.rs        # Sync mutation guard for all mutating actions + modal confirmations
└── ui/
    ├── repos_pane.rs    # Move pagination indicator to bottom-right border with badge-aware width; quiet/blank during first-load sync
    ├── lists_pane.rs    # Quiet/blank during first-load sync (no "No lists yet..." prompt)
    ├── detail_pane.rs   # Quiet/blank details during first-load sync; add RibbonContext::Syncing hiding mutation hints while syncing
    ├── modal/mod.rs     # Render centered Sync modal overlay during first-load sync using shared generic modal frame
    └── mod.rs           # Wire first-load Sync modal overlay + update integration render tests
```

**Structure Decision**: All changes fit directly into the existing TEA module boundaries (`src/app/` for state transitions, `src/ui/` for pure view rendering) with no new modules or dependencies required.

## Complexity Tracking

No constitution violations or complexity exceptions.

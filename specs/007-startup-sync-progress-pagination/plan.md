# Implementation Plan: Engaging Startup Sync Progress and Dynamic Pane Pagination

**Branch**: `feat/startup-sync-progress-pagination` | **Date**: 2026-12-21 | **Spec**: [spec.md](./spec.md)  
**Input**: Feature specification from `specs/007-startup-sync-progress-pagination/spec.md`

## Summary

Deliver an immediately responsive startup experience with animated sync progress and live item counts, plus dynamic height-aware pagination with border indicators and `PgUp`/`PgDn` page-jump navigation for both the Lists and Repos panes—using zero new dependencies and preserving `gh-starry`'s pure Elm/TEA architecture.

## Technical Context

**Language/Version**: Rust (Edition 2024, MSRV per `Cargo.toml`)  
**Primary Dependencies**: `ratatui`, `crossterm`, `tokio`, `reqwest`, `serde`, `serde_json`, `thiserror`, `anyhow` (zero new crates)  
**Storage**: None (GitHub.com is single source of truth)  
**Testing**: `cargo nextest run` (unit tests + `ratatui::backend::TestBackend` UI tests)  
**Target Platform**: macOS / Linux terminal (`gh starry` extension)  
**Project Type**: Pure TUI CLI binary (`gh-starry`)  
**Performance Goals**: First TUI frame in `< 100ms`; smooth ~10 FPS spinner cadence (`100ms` tick); zero unnecessary `.clone()` in `view()`  
**Constraints**: Panic-free (`deny(unwrap_used, expect_used)`), `clippy::pedantic` with `-D warnings`, strict TEA separation  
**Scale/Scope**: 0 to 10,000+ starred repositories, 0 to 100+ Star Lists, terminal sizes `60x16` to `300x100`

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Idiomatic, Panic-Free Rust**: PASS — All pagination math uses saturating arithmetic and `.max(1)` guards; zero `unwrap()`/`expect()` in production code; `clippy::pedantic` clean.
- **II. Lean Footprint & Single Source of Truth**: PASS — Zero new crates; no local database or cache; pure TUI.
- **III. Elm-Style Testable Architecture (TEA)**: PASS — `PaginationInfo`, `SyncProgress`, spinner frame progression, and `PageUp`/`PageDown` transitions are 100% pure in `src/domain/` and `src/app/`; `view()` takes `&AppState` with zero mutation.
- **IV. Safe, Transparent GitHub Mutations**: PASS — Read-only sync progress and local viewport pagination; no mutation behavior altered.
- **V. Mandatory Quality Gates**: PASS — All 4 gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) will be verified.

## Project Structure

### Documentation (this feature)

```text
specs/007-startup-sync-progress-pagination/
├── plan.md              # This file
├── research.md          # Phase 0 architecture decisions
├── data-model.md        # SyncProgress, PaginationInfo, AppState/Action additions
├── quickstart.md        # Automated & manual validation guide
└── tasks.md             # Phase 2 task breakdown (created by /speckit-tasks)
```

### Source Code (repository root)

```text
src/
├── domain/
│   ├── mod.rs           # Export pagination module
│   ├── models.rs        # SyncPhase, SyncProgress (or in app/state.rs)
│   └── pagination.rs    # NEW: PaginationInfo, compute_pagination, format_page_indicator
├── app/
│   ├── action.rs        # Tick, SyncProgress, ViewportResized, PageDown, PageUp
│   ├── state.rs         # sync_progress, spinner_frame, has_synced_once, lists_page_size, repos_page_size
│   └── update.rs        # Pure handlers for Tick, SyncProgress, ViewportResized, PageDown, PageUp
├── github/
│   └── client.rs        # fetch_all_with_progress emitting incremental SyncProgress per page
├── ui/
│   ├── mod.rs           # compute_pane_page_sizes helper
│   ├── header.rs        # Animated Braille spinner + formatted SyncProgress in center zone
│   ├── lists_pane.rs    # Paginated slice + right-aligned border page indicator
│   ├── repos_pane.rs    # Initial loading state + paginated slice + right-aligned border page indicator
│   └── modal.rs         # Document PgUp / PgDn in Help modal
└── main.rs              # Immediate first draw, 100ms Tick, Event::Resize -> ViewportResized, PgUp/PgDn keybindings, progress channel in FetchAll
```

**Structure Decision**: Extends the existing 5-module TEA layout (`domain/`, `app/`, `github/`, `ui/`, `main.rs`) with one new pure module `src/domain/pagination.rs`.

## Complexity Tracking

No constitution violations. Zero new dependencies.

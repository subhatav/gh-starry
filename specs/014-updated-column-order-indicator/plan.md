# Implementation Plan: Updated Column Date Accuracy & Repo Re-ordering Indicator UX

**Branch**: `fix/updated-column-and-order-indicator` | **Date**: 2026-12-22 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `specs/014-updated-column-order-indicator/spec.md`

## Summary

1. Fix the `Updated` column (and `Updated` sort, details, and exports) by querying `pushedAt` alongside `updatedAt` in `FETCH_STARRED_REPOS_QUERY` and mapping `pushedAt` with a fallback to `updatedAt` when null/empty.
2. Fix `move_selected_repo` (and `reverse_active_list_order` edge case) in `src/app/update.rs` so that when manual reordering restores the synced GitHub order (`!is_list_dirty`), `list_orders` removes the entry and automatically reverts to `ListOrderState::GitHubOrder`.
3. Streamline Repos pane chrome in `src/ui/repos_pane.rs` and `src/domain/sort.rs`: keep the top border strictly for list name, count, and pagination; move non-default compact order badges (hidden in `GitHubOrder`), filter badges, and selection counts to the bottom-left border.

## Technical Context

**Language/Version**: Rust (Edition 2024, MSRV per `Cargo.toml`)
**Primary Dependencies**: `ratatui`, `crossterm`, `tokio`, `reqwest`, `serde`, `serde_json`, `thiserror`, `anyhow` (zero new dependencies)
**Storage**: N/A (in-memory TEA `AppState`; GitHub.com is single source of truth)
**Testing**: `cargo nextest run` (pure unit tests + Ratatui `TestBackend` rendering tests)
**Target Platform**: Cross-platform terminal (macOS, Linux, Windows)
**Project Type**: Single-crate Rust TUI binary (`gh-starry`)
**Performance Goals**: Zero additional API calls; instant synchronous UI rendering
**Constraints**: `clippy::pedantic`, no `unwrap_used`/`expect_used` in non-test code, zero unused deps (`cargo machete`)
**Scale/Scope**: 4 source files modified (`src/github/queries.rs`, `src/github/client.rs`, `src/domain/sort.rs`, `src/app/update.rs`, `src/ui/repos_pane.rs` — 5 small, surgical edits)

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Idiomatic, Panic-Free Rust**: PASS — uses `Option<String>` and `.filter(|s| !s.is_empty()).unwrap_or(...)`, zero `unwrap()`/`expect()` in non-test code.
- **II. Lean Footprint & Single Source of Truth**: PASS — zero new dependencies, no local persistence, GitHub.com remains single source of truth.
- **III. Elm-Style Testable Architecture (TEA)**: PASS — `compact_badge()` is pure domain logic in `src/domain/sort.rs`; state transition fix is pure `update()` logic in `src/app/update.rs`; rendering stays pure in `src/ui/repos_pane.rs`.
- **IV. Safe, Transparent GitHub Mutations**: PASS — no changes to mutation logic; only read query adds `pushedAt`.
- **V. Mandatory Quality Gates**: PASS — plan includes running `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete`.

## Project Structure

### Documentation (this feature)

```text
specs/014-updated-column-order-indicator/
├── plan.md              # This file
├── research.md          # Phase 0 research & design decisions
├── data-model.md        # Phase 1 entity & state transition details
├── quickstart.md        # Phase 1 validation & test guide
├── checklists/
│   └── requirements.md  # Spec quality checklist
└── tasks.md             # Phase 2 task breakdown
```

### Source Code (repository root)

```text
src/
├── github/
│   ├── queries.rs       # Add pushedAt to FETCH_STARRED_REPOS_QUERY & RepositoryNodeDto
│   └── client.rs        # Map pushed_at with updated_at fallback into Repository.updated_at
├── domain/
│   └── sort.rs          # Add ListOrderState::compact_badge() + unit tests
├── app/
│   └── update.rs        # Revert list_orders to GitHubOrder when manual reorder restores synced order
└── ui/
    └── repos_pane.rs    # Top border: name/count/pagination only; bottom-left: compact order, filter, selection
```

## Complexity Tracking

No constitution violations; no complexity justifications required.

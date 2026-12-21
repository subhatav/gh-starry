# Implementation Plan: Sorting and Reordering Star Lists on GitHub.com

**Branch**: `003-sort-reorder-push` | **Date**: 2026-12-20 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/003-sort-reorder-push/spec.md`

## Summary

Implement in-memory dynamic sorting (`s`), reversing (`S`), manual reordering (`J`/`K`), Undo (`u`),
a pure O(N) Minimal-Diff Reorder Planner (`src/domain/sort.rs`) grounded in Feature 001's empirical
FIFO `UserList.items` spike, a Confirm Push (`P`) modal with exact API call count & rate-limit
check, a paced sequential executor (`src/github/sync_order.rs`) with live progress bar and fast
targeted single-list re-fetch on completion or failure, and an unsaved-order Quit confirmation modal.

## Technical Context

**Language/Version**: Rust (Edition 2024, stable toolchain)

**Primary Dependencies**: Existing lean set (`ratatui`, `crossterm`, `tokio`, `reqwest` with
`rustls-tls`, `serde`, `serde_json`, `thiserror`, `anyhow`) — zero new crates added

**Storage**: None (GitHub.com is the single source of truth; staged orders live strictly in memory)

**Testing**: `cargo nextest run` (pure unit tests for all 5 sort modes, manual swap, minimal-diff
planner + simulation round-trips, modal flows, and failure recovery)

**Target Platform**: macOS & Linux terminal emulators (ANSI + UTF-8)

**Project Type**: Single standalone Rust binary (`gh-starry`)

**Performance Goals**: Zero-latency in-memory sorting/reordering; O(N) minimal-diff planning; fast
targeted single-list re-fetch (~1–2s) instead of full 30–40s `fetch_all()`

**Constraints**: Zero `unwrap_used`/`expect_used` in non-test code; `clippy::pedantic` with
`-D warnings`; zero new dependencies; strict preservation of all other Star Lists on every move

**Scale/Scope**: Arbitrary Star List sizes with minimal API calls (`<= 2 * N`, often much smaller)

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Idiomatic, Panic-Free Rust**: PASS — Rust 2024 idioms, `clippy::pedantic`, zero
  `unwrap_used`/`expect_used` in non-test code.
- **II. Lean Footprint & Single Source of Truth**: PASS — zero new dependencies, no SQLite, pure TUI.
- **III. Elm-Style Testable Architecture (TEA)**: PASS — `src/domain/sort.rs` and `src/app/update.rs`
  are 100% pure and unit-tested without TTY or network.
- **IV. Safe, Transparent GitHub Mutations**: PASS — in-memory staging, exact mutation-count &
  rate-limit preview, strict preservation of other Star Lists, `250ms` paced sequential execution,
  fail-fast halt + targeted re-fetch on error, and unsaved-order quit guard.
- **V. Mandatory Quality Gates**: PASS — `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo nextest run`, `cargo machete`.

*Post-Design Re-Check*: All 5 principles remain satisfied with zero violations.

## Project Structure

### Documentation (this feature)

```text
specs/003-sort-reorder-push/
├── plan.md                   # This file
├── research.md               # Phase 0 research decisions (FIFO minimal-diff + 250ms pacing)
├── data-model.md             # SortMode, ReorderPlan, PushProgress, staged_orders, Actions/Effects
├── quickstart.md             # Validation guide
├── checklists/
│   └── requirements.md       # Spec quality checklist
└── tasks.md                  # Phase 2 output (/speckit-tasks)
```

### Source Code (repository root)

```text
src/
├── main.rs                # Keybindings (s/S/J/K/u/P) + PushListOrder async dispatch with progress channel
├── domain/
│   ├── mod.rs             # Export sort module (SortMode, ReorderPlan, sort_repo_ids, plan_minimal_reorder)
│   └── sort.rs            # Pure sorting, reverse, manual swap, O(N) minimal-diff planner + unit tests
├── app/
│   ├── state.rs           # staged_orders, PushProgress, new ModalState variants, dirty helpers
│   ├── action.rs          # Sort, reorder, undo, push confirm, progress, and completion Actions/Effects
│   └── update.rs          # Pure staging, modal transitions, push reconciliation, quit guard + unit tests
├── github/
│   ├── mod.rs             # Export sync_order module
│   ├── client.rs          # Add fast fetch_single_list_items(list_id) for targeted post-push refresh
│   └── sync_order.rs      # Paced sequential executor preserving other lists + live progress streaming
└── ui/
    ├── lists_pane.rs      # Dirty (*) indicator next to modified Star Lists
    ├── repos_pane.rs      # *unsaved order indicator in title
    ├── detail_pane.rs     # Updated keybinding hints ([s] Sort [J/K] Move [P] Push [u] Undo)
    └── modal.rs           # SortPicker, ConfirmPush, PushInProgress (Gauge), and ConfirmQuit modals
```

**Structure Decision**: Matches `IDEA.md`'s planned `src/domain/sort.rs` and `src/github/sync_order.rs`
modules with zero new external crates.

## Complexity Tracking

No constitution violations; table not required.

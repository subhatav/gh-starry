# Implementation Plan: Modern Layout Overhaul, Top Status Header, and Responsive Resizing

**Branch**: `006-modern-layout-header-resizing` | **Date**: 2026-12-21 | **Spec**: [spec.md](./spec.md)  
**Input**: Feature specification from `/specs/006-modern-layout-header-resizing/spec.md`

## Summary

Modernize the `gh-starry` TUI layout and visual hierarchy while strictly preserving Elm/TEA purity and zero new crate dependencies:
1. Add a 3-zone **Top Header Bar** (`src/ui/header.rs`) showing app title + `@username` (left), live sync/status/toast messages (center), and responsively abbreviated Rate Limit (right), while removing status and rate-limit from the bottom bar.
2. Apply **rounded borders** (`BorderType::Rounded`) consistently across all panes and modals via `src/ui/theme.rs`.
3. Widen the default left sidebar to **~30%** (clamped within min/max bounds), split it vertically into a compact **Views** box (`All Stars`, `Uncategorized`) and a scrollable **Lists** box with unified vertical navigation, and add **`[` / `]`** interactive pane resizing.
4. Add a **minimum terminal size guard (`< 60x16`)** rendering a centered "Terminal too small" screen instead of distorted widgets.
5. Enable **2–3 line word-wrapping** for repository descriptions in the bottom detail pane and add a scrollable **Repo Detail modal** (`Enter` or `i`) displaying full description, all topics, language, stars, list memberships, and URL.

## Technical Context

**Language/Version**: Rust (MSRV 1.88+, edition 2024)  
**Primary Dependencies**: `ratatui` 0.30, `crossterm` (existing — zero new crates)  
**Storage**: N/A (in-memory Elm/TEA `AppState` only; no persistent local state)  
**Testing**: `cargo nextest run` (unit tests for `update.rs`, layout helpers, and `ratatui::backend::TestBackend` rendering)  
**Target Platform**: Cross-platform terminal (macOS, Linux, Windows via `crossterm`)  
**Project Type**: Pure TUI desktop/terminal application (`gh-starry`)  
**Performance Goals**: Zero unnecessary `.clone()` in `view()`, instant resize/key response, zero allocations in hot render paths where avoidable  
**Constraints**: Strict `clippy::pedantic`, `#![deny(clippy::unwrap_used, clippy::expect_used)]` in non-test code, zero panics on any terminal size down to `0x0`  
**Scale/Scope**: Touches `src/app/` (`state.rs`, `action.rs`, `update.rs`), `src/ui/` (`mod.rs`, `header.rs`, `theme.rs`, `lists_pane.rs`, `repos_pane.rs`, `detail_pane.rs`, `modal.rs`), and `src/main.rs` (keybinding router)

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Idiomatic, Panic-Free Rust**: PASS — All width/scroll math uses saturating/clamped integer arithmetic; zero `unwrap()`/`expect()` in non-test code; `clippy::pedantic` clean.
- **II. Lean Footprint & Single Source of Truth**: PASS — Zero new crates added to `Cargo.toml`; no local config/state files; split width is in-memory only.
- **III. Elm-Style Testable Architecture (TEA)**: PASS — All state changes (`sidebar_width_pct`, `Modal::RepoDetail { scroll }`) are pure transitions in `update.rs`; all layout helpers (`compute_sidebar_width`, `format_rate_limit`) and `TestBackend` views are 100% unit-testable without a TTY or network.
- **IV. Safe, Transparent GitHub Mutations**: PASS — No GitHub mutations are altered; rate-limit visibility is improved by moving it to the always-visible Top Header Bar.
- **V. Mandatory Quality Gates**: PASS — Plan requires `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete` before completion.

*Post-Design Re-Check*: All five constitutional principles remain satisfied with zero deviations.

## Project Structure

### Documentation (this feature)

```text
specs/006-modern-layout-header-resizing/
├── plan.md              # This file
├── research.md          # Phase 0 design decisions
├── data-model.md        # Phase 1 state & action transitions
├── quickstart.md        # Validation & smoke-test guide
├── checklists/
│   └── requirements.md  # Spec quality checklist
└── tasks.md             # Phase 2 task breakdown
```

### Source Code (repository root)

```text
src/
├── app/
│   ├── action.rs        # Add ResizeSidebarShrink, ResizeSidebarGrow, OpenRepoDetail
│   ├── state.rs         # Add sidebar_width_pct: u16, Modal::RepoDetail { scroll: u16 }
│   └── update.rs        # Pure handlers for resize clamping & RepoDetail open/scroll/close
├── ui/
│   ├── mod.rs           # Top Header + Main + Detail vertical split, <60x16 guard, compute_sidebar_width
│   ├── header.rs        # NEW: 3-zone Top Header Bar + responsive format_rate_limit
│   ├── theme.rs         # Add rounded_block() helper + header styles
│   ├── lists_pane.rs    # Split vertically into compact Views box + scrollable Lists box
│   ├── repos_pane.rs    # Apply rounded borders
│   ├── detail_pane.rs   # 2-3 line wrapped description; remove status/toast/rate-limit from footer
│   └── modal.rs         # Apply rounded borders to all modals; add RepoDetail modal renderer
└── main.rs              # Map '[', ']', 'Enter', 'i' in normal mode and RepoDetail modal keys
```

## Complexity Tracking

No constitution violations or extra dependencies introduced.

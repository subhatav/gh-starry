# Implementation Plan: UI Alignment Fixes, Resize Clamping, Sync Loader Deduplication, and Redesigned Repo Detail Modal

**Branch**: `fix/ui-polish-and-detail-modal` | **Date**: 2026-12-21 | **Spec**: [spec.md](./spec.md)
**Input**: Feature specification from `specs/009-ui-polish-detail-modal/spec.md`

## Summary

Deliver four focused UI/UX polish and bugfix improvements in `gh-starry` while strictly preserving Elm/TEA purity, zero new crate dependencies, panic-free Rust, and strict `clippy::pedantic` compliance:
1. Clamp stored `sidebar_width_pct` directly to effective visual min/max bounds for the active terminal width so `[` and `]` respond on the very first keypress in both directions.
2. Reserve a fixed 2-character leading gutter (`HighlightSpacing::Always`) in both Views and Lists sidebar panes so text never shifts horizontally when focus changes, while keeping smooth `Up`/`Down` and `Tab`/`Shift+Tab` switching.
3. Deduplicate startup sync loading indicators by gating the top header spinner on `state.has_synced_once` so initial boot renders only the centered main-pane loader and background refreshes render only the top header spinner.
4. Make the bottom detail bar single-line with Unicode-safe `...` truncation, and redesign the Repo Detail modal (`Enter` / `i`) with styled metadata badges, scrollable word-wrapped description, and proportional keyboard resizing (`+`/`=` / `-` / `0`) remembered for the session.

## Technical Context

**Language/Version**: Rust (Edition 2024, MSRV 1.88+)
**Primary Dependencies**: `ratatui`, `crossterm`, `tokio`, `reqwest`, `serde`, `serde_json`, `thiserror`, `anyhow` (zero new crates)
**Storage**: In-memory only (GitHub.com is single source of truth; modal size is session-local in `AppState`)
**Testing**: `cargo nextest run` (unit tests + headless `ratatui::backend::TestBackend` render tests)
**Target Platform**: Cross-platform terminal UI (`gh starry` CLI extension)
**Project Type**: Single-crate Rust TUI binary (`src/app/`, `src/domain/`, `src/ui/`, `src/github/`, `src/export/`)
**Performance Goals**: Zero unnecessary `.clone()` in `view()`, instant keypress response, zero rendering panics across terminal sizes `>= 60x16`
**Constraints**: Elm/TEA architecture (`State -> Action -> pure update() -> view()`), `clippy::pedantic`, deny `unwrap_used`/`expect_used` in non-test code, `cargo machete` clean

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Idiomatic, Panic-Free Rust**: PASS — All arithmetic uses saturating/clamped operations (`saturating_sub`, `clamp`, `u16::try_from(...).unwrap_or(...)`), Unicode-safe char-boundary truncation, zero `unwrap()`/`expect()` in production code.
- **II. Lean Footprint & Single Source of Truth**: PASS — Zero new crates added; `detail_modal_size_pct` is session-local in memory only (no disk persistence).
- **III. Elm-Style Testable Architecture (TEA)**: PASS — All resize clamping, modal resize, and scroll state transitions live in pure `update()` (`src/app/update.rs`) and pure helpers (`src/ui/`), 100% unit-testable without a live TTY.
- **IV. Safe, Transparent GitHub Mutations**: PASS — No GitHub API mutations are added or modified.
- **V. Mandatory Quality Gates**: PASS — Every phase verified with `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete`.

## Project Structure

### Documentation (this feature)

```text
specs/009-ui-polish-detail-modal/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── spec.md
├── checklists/
│   └── requirements.md
└── tasks.md             # Created by /speckit-tasks
```

### Source Code (repository root)

```text
src/
├── main.rs              # Keybindings for RepoDetail (+/=, -, 0) & initial terminal size
├── app/
│   ├── action.rs        # ResizeModalGrow, ResizeModalShrink, ResizeModalReset
│   ├── state.rs         # terminal_width/height, detail_modal_size_pct, clamping helpers
│   └── update.rs        # Pure resize clamping & modal resize/scroll state transitions
└── ui/
    ├── mod.rs           # effective_sidebar_pct_bounds(), compute_sidebar_width()
    ├── lists_pane.rs    # Fixed-width leading gutter (HighlightSpacing::Always)
    ├── header.rs        # Gate header sync indicator on state.has_synced_once
    ├── detail_pane.rs   # Single-line Unicode-safe `...` truncation
    ├── modal.rs         # Redesigned Repo Detail modal with badges, scroll, proportional resize
    └── theme.rs         # Badge styles for stars, language, topics, Star Lists
```

**Structure Decision**: Strictly follows existing `gh-starry` module boundaries (`src/app/` for pure TEA state/actions/updates, `src/ui/` for pure rendering, `src/main.rs` for input mapping).

## Complexity Tracking

No constitution violations or exceptions required.

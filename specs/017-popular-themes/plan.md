# Implementation Plan: Popular Themes & Semantic Theme Tokens

**Branch**: `feat/popular-themes` | **Date**: 2026-12-22 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `specs/017-popular-themes/spec.md`

## Summary

Replace `gh-starry`'s hardcoded ANSI color scheme with a centralized semantic theme token system supporting 2 curated developer themes (**GitHub** [default: **GitHub Dark**] and **GruvBox**), each with **Dark** and **Light** variants (4 palettes total). Add a 2D Theme Picker modal (`t` to open, `↑`/`↓` or `j`/`k` for theme family, `←`/`→` or `h`/`l` for Dark/Light variant, live preview, `Enter` to confirm, `Esc` to revert) with session-only state and zero disk writes.

## Technical Context

**Language/Version**: Rust (edition 2024, MSRV 1.88)
**Primary Dependencies**: `ratatui 0.30`, `crossterm 0.29`, `tokio 1.42`, `reqwest 0.12`, `serde 1.0`, `thiserror 2.0`, `anyhow 1.0` (zero new dependencies)
**Storage**: None (session-only in `AppState`, zero disk writes)
**Testing**: `cargo nextest run` (unit tests for domain theme types, pure TEA state transitions, and headless `ratatui::backend::TestBackend` rendering checks)
**Target Platform**: Cross-platform TUI (macOS, Linux, Windows terminals)
**Project Type**: Single Rust binary + library crate (`gh-starry`)
**Performance Goals**: Single-frame (< 50 ms) full-TUI theme switch with zero allocations on palette lookup (`const` palettes)
**Constraints**: `clippy::pedantic` with `unwrap_used = "deny"`, `expect_used = "deny"`, zero warnings, zero unused dependencies (`cargo machete`)
**Scale/Scope**: 2 theme families × 2 variants = 4 palettes; ~10 files touched across `src/domain/`, `src/app/`, `src/input.rs`, and `src/ui/`

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Idiomatic, Panic-Free Rust**: PASS — All theme lookup functions are total (`match` over closed enums, no `unwrap`/`expect`, `const` palettes).
- **II. Lean Footprint & Single Source of Truth**: PASS — Zero new crates, zero disk writes, session-only UI theme state, pure TUI with no CLI flags.
- **III. Elm-Style Testable Architecture (TEA)**: PASS — `ThemeFamily`, `ThemeVariant`, `ThemeId` live in `src/domain/theme.rs`; Theme Picker transitions live in pure `src/app/modal_update.rs`; `src/ui/` renders purely from `&AppState`.
- **IV. Safe, Transparent GitHub Mutations**: PASS — Theme switching is purely local presentation and never triggers GitHub API calls or alters staged reorder state.
- **V. Mandatory Quality Gates**: PASS — Plan enforces `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete`.

## Project Structure

### Documentation (this feature)

```text
specs/017-popular-themes/
├── plan.md              # This file
├── research.md          # Phase 0 research & palette decisions
├── data-model.md        # Domain types, TEA state transitions, semantic tokens
├── quickstart.md        # Validation & smoke-test guide
└── tasks.md             # Phase 2 task breakdown (/speckit-tasks)
```

### Source Code (repository root)

```text
src/
├── domain/
│   ├── mod.rs           # Export pub mod theme;
│   └── theme.rs         # NEW: ThemeFamily, ThemeVariant, ThemeId (pure, no ratatui)
├── app/
│   ├── action.rs        # Add Action::OpenThemePicker
│   ├── state.rs         # Add AppState.theme: ThemeId, ModalState::ThemePicker
│   ├── update.rs        # Handle Action::OpenThemePicker
│   └── modal_update.rs  # Handle 2D navigation, live preview, Enter confirm, Esc revert
├── input.rs             # Bind 't' -> Action::OpenThemePicker (normal mode)
└── ui/
    ├── theme.rs         # Refactor to ThemePalette (4 const palettes + semantic Style methods)
    ├── mod.rs           # Resolve palette once per frame, paint root surface, pass &ThemePalette
    ├── header.rs        # Consume &ThemePalette
    ├── lists_pane.rs    # Consume &ThemePalette
    ├── repos_pane.rs    # Consume &ThemePalette
    ├── detail_pane.rs   # Consume &ThemePalette
    └── modal/
        ├── mod.rs       # Dispatch ThemePicker modal + pass &ThemePalette to all modals
        ├── details.rs   # Consume &ThemePalette
        ├── forms.rs     # Consume &ThemePalette
        ├── help.rs      # Consume &ThemePalette + document 't' Theme Picker keybinding
        └── theme_picker.rs # NEW: 2D Theme Picker modal (GitHub/GruvBox × Dark/Light)
```

**Structure Decision**: Follows the existing `domain/` → `app/` → `ui/` TEA module boundaries with two new focused files (`src/domain/theme.rs` and `src/ui/modal/theme_picker.rs`) and zero new dependencies.

## Complexity Tracking

No constitution violations or exceptions required.

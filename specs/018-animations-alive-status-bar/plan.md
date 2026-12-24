# Implementation Plan: Lively TUI Animations, Alive Status Bar, Unified Modals & Quit Confirmation

**Branch**: `feat/animations-and-alive-status-bar` | **Date**: 2026-12-22 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `specs/018-animations-alive-status-bar/spec.md`

## Summary

Deliver a responsive, low-overhead animation system and redesigned "alive" top status bar in `gh-starry`, fix any modal blocking of background ticks/animations, standardize every modal across the app using a shared modal chrome & adaptive footer component, and enhance the quit-confirmation flow with an intuitive panic-exit escape hatch (`q` again while modal is open, or `Ctrl+C` anytime) when staged changes or active sync/push exist.

## Technical Context

**Language/Version**: Rust (Edition 2024, strict `clippy::pedantic`, `unwrap_used` / `expect_used` denied in non-test code)
**Primary Dependencies**: `ratatui`, `crossterm`, `tokio` (minimal features), `reqwest`, `serde`, `serde_json`, `thiserror`, `anyhow` (zero new crates)
**Storage**: None (in-memory Elm-style `AppState`; GitHub.com remains single source of truth)
**Testing**: `cargo nextest run` (unit tests for pure TEA state transitions, header/modal geometry & rendering, and input mapping)
**Target Platform**: Cross-platform terminal (macOS / Linux / Windows) via `crossterm` + `ratatui`
**Project Type**: Pure TUI single binary (`gh-starry`)
**Performance Goals**: Adaptive tick cadence (200ms idle / 80ms active), zero unnecessary per-frame heap allocations in hot render paths (use static lookup tables `&'static [&'static str]` and stack/reused buffers where feasible), negligible idle CPU overhead
**Constraints**: Pure TEA (`State -> Action -> update() -> view()`), zero panics, full dark/light theme compatibility across all 4 built-in themes using `ThemePalette::animation_accent` and semantic tokens
**Scale/Scope**: 12+ modal variants across `src/ui/modal/*`, top header bar in `src/ui/header.rs`, main event loop in `src/main.rs`, input mapping in `src/input.rs`, state/update in `src/app/*`

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Idiomatic, Panic-Free Rust**: PASS — All new code uses pure Rust, checked/saturating arithmetic, zero `unwrap()`/`expect()` in non-test code, and passes `cargo clippy --all-targets -- -D warnings`.
- **II. Lean Footprint & Single Source of Truth**: PASS — Zero new dependencies; no local persistence; pure TUI.
- **III. Elm-Style Testable Architecture (TEA)**: PASS — `AnimationState`, adaptive cadence predicate, modal footer layout, and quit-confirmation / panic-exit transitions are pure functions in `src/app/` and `src/ui/` fully unit-testable without a TTY or network.
- **IV. Safe, Transparent GitHub Mutations**: PASS — Quit confirmation explicitly protects staged/dirty reorders and active sync/push operations; panic-exit restores terminal cleanly via existing `TerminalGuard`.
- **V. Mandatory Quality Gates**: PASS — Every phase concludes with `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete`.

## Project Structure

### Documentation (this feature)

```text
specs/018-animations-alive-status-bar/
├── plan.md              # This file
├── research.md          # Phase 0 design decisions
├── data-model.md        # Phase 1 state & layout entities
├── quickstart.md        # Validation & verification guide
├── checklists/
│   └── requirements.md  # Spec quality checklist
└── tasks.md             # Phase 2 task breakdown
```

### Source Code (repository root)

```text
src/
├── main.rs                  # Adaptive tick loop (200ms idle / 80ms active), non-blocking modal ticks
├── input.rs                 # Quit confirmation & panic-exit keybindings (second `q`, `Ctrl+C`)
├── app/
│   ├── action.rs            # Action::ForceQuit (panic-exit) if needed alongside Action::Tick / Action::Quit
│   ├── state.rs             # AnimationState (tick/phase, action pulse), ConfirmQuit { dirty_count, active_op }
│   ├── update.rs            # Pure Action::Tick (never blocked by modals), action pulse triggers, Quit trigger
│   └── modal_update.rs      # ConfirmQuit confirm/cancel/panic-exit handling
└── ui/
    ├── theme.rs             # Semantic key-hint helper styles + animation_accent usage
    ├── header.rs            # Redesigned alive top status bar (static brand, live pill, calm breathing Ready indicator)
    └── modal/
        ├── mod.rs           # Shared modal chrome (frame, top divider `─`, adaptive ModalFooter, keycap badges)
        ├── forms.rs         # AccountAuth, ListForm, ManageLists, Export standardized to shared chrome/footer
        ├── details.rs       # ListDetail, RepoDetail standardized to shared chrome/footer
        ├── help.rs          # Help modal standardized to shared chrome/footer
        └── theme_picker.rs  # ThemePicker standardized to shared chrome/footer
```

**Structure Decision**: Extend the existing TEA + modular `src/ui/modal/` layout cleanly with zero new crates or top-level directories.

## Complexity Tracking

No constitution violations; no complexity exceptions required.

# Implementation Plan: First-Class Mouse Support with Keyboard-First Ergonomics

**Branch**: `feat/mouse-support` | **Date**: 2026-12-23 | **Spec**: [spec.md](spec.md)  
**Input**: Feature specification from `specs/019-mouse-support/spec.md`

## Summary

Add first-class, strict-minimal mouse support (single-click selection/focus and mouse-wheel scrolling across main panes and modals, plus safe backdrop dismissal for non-blocking modals) while preserving keyboard-first ergonomics and `gh-starry`'s pure Elm Architecture (TEA). Mouse capture is always-on during active TUI sessions (with guaranteed cleanup in `TerminalGuard::drop` and the panic hook), and native terminal text selection (`Shift`/`Option`+drag) is documented in the Help modal.

## Technical Context

**Language/Version**: Rust (Edition 2024, existing workspace toolchain)  
**Primary Dependencies**: `ratatui`, `crossterm` (already in `Cargo.toml` — zero new crates)  
**Storage**: N/A (in-memory `AppState`, GitHub.com single source of truth)  
**Testing**: `cargo nextest run` (pure unit tests, no TTY required)  
**Target Platform**: Cross-platform terminal (macOS/Linux terminals supporting SGR/crossterm mouse events)  
**Project Type**: Pure TUI desktop/CLI binary (`gh-starry`)  
**Performance Goals**: Zero perceptible latency on click/scroll; zero allocations on ignored `Moved`/`Drag` events  
**Constraints**: Strict `clippy::pedantic`, zero `unwrap`/`expect` in non-test code, zero new dependencies, pure TEA state transitions  
**Scale/Scope**: ~6–8 existing source files touched + 1 new pure `src/ui/hit_map.rs` module

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Idiomatic, Panic-Free Rust**: PASS — Pure `u16`/`usize` saturating arithmetic for all coordinate math; zero `unwrap()`/`expect()`; `clippy::pedantic` clean.
- **II. Lean Footprint & Single Source of Truth**: PASS — Uses `crossterm` and `ratatui` already in `Cargo.toml`; zero new dependencies, zero local storage.
- **III. Elm-Style Testable Architecture (TEA)**: PASS — `LayoutHitMap::compute(area, state)` and `input::map_mouse_to_action(mouse, area, state)` are 100% pure; all state transitions happen in `app::update()` / `app::modal_update()` and are unit-tested without a TTY.
- **IV. Safe, Transparent GitHub Mutations**: PASS — Mouse events never bypass confirmation modals or sync/push guards; backdrop clicks are explicitly ignored on `ConfirmDeleteList`, `ConfirmPush`, `PushInProgress`, `ConfirmQuit`, and onboarding/validating `AccountAuth`.
- **V. Mandatory Quality Gates**: PASS — Plan includes `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete`.

## Project Structure

### Documentation (this feature)

```text
specs/019-mouse-support/
├── plan.md              # This file
├── research.md          # Phase 0 decisions
├── data-model.md        # Hit-map and Action definitions
├── quickstart.md        # Validation guide
├── checklists/
│   └── requirements.md  # Spec quality checklist (16/16)
└── tasks.md             # Phase 2 task breakdown
```

### Source Code (repository root)

```text
src/
├── main.rs              # EnableMouseCapture/DisableMouseCapture in TerminalGuard & panic hook; Event::Mouse dispatch
├── input.rs             # Pure map_mouse_to_action() alongside map_key_to_action()
├── app/
│   ├── action.rs        # New mouse Action variants (SelectViewRow, SelectListRow, SelectRepoRow, ScrollLists, ScrollRepos, ModalClickItem, ModalScroll)
│   ├── update.rs        # Pure handlers for workspace mouse actions + unit tests
│   └── modal_update.rs  # Pure handlers for modal click/scroll + backdrop guardrails + unit tests
└── ui/
    ├── mod.rs           # Export hit_map; share layout geometry with render()
    ├── hit_map.rs       # NEW: Pure LayoutHitMap & hit-test coordinate mapping + unit tests
    └── modal/
        ├── mod.rs       # Shared modal Rect computation helpers reused by hit_map.rs
        └── help.rs      # Document mouse usage & Shift/Option+drag text-selection tip
```

**Structure Decision**: Follow the existing `gh-starry` module layout (`src/ui/`, `src/input.rs`, `src/app/`, `src/main.rs`) with one new pure module `src/ui/hit_map.rs` so rendering and hit-testing share a single source of geometry truth.

## Complexity Tracking

No constitution violations; zero new dependencies; strict-minimal gesture scope keeps implementation lean and maintainable.

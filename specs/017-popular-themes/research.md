# Research: Popular Themes & Semantic Theme Tokens

**Feature**: `017-popular-themes` | **Date**: 2026-12-22

## Decision 1: Palette Color Representation & Terminal Compatibility

- **Decision**: Define all 4 curated palettes (`GitHub Dark`, `GitHub Light`, `GruvBox Dark`, `GruvBox Light`) using `ratatui::style::Color::Rgb(r, g, b)` truecolor values with explicit full-canvas surface fills (`surface`, `surface_elevated`, `surface_subtle`) so Light and Dark themes render accurately regardless of the user's underlying terminal background color.
- **Rationale**: Using `Color::Rgb` gives faithful, recognizable developer palettes (GitHub Primer, GruvBox Dark/Light) and guarantees high contrast on both dark and light terminals when the root frame clears/fills with `theme.surface`. Modern terminals (iTerm2, Ghostty, Kitty, WezTerm, Alacritty, Windows Terminal, VS Code integrated terminal) support 24-bit color natively, and `crossterm` automatically quantizes `Color::Rgb` to the nearest 256/16-color index on legacy terminals without panicking.
- **Alternatives considered**:
  - *ANSI 16-color indices (`Color::Cyan`, `Color::DarkGray`, etc.)*: Rejected because ANSI colors depend on the user's terminal theme and cannot distinguish GitHub vs. GruvBox or reliably render Light variants on a dark terminal.
  - *External palette crates*: Rejected per Constitution Principle II (Lean Footprint — zero new dependencies needed).

## Decision 2: Semantic Token Architecture (`ThemePalette` + `Theme` Methods)

- **Decision**: Introduce `ThemeFamily` (`GitHub`, `Gruvbox`), `ThemeVariant` (`Dark`, `Light`), and `ThemeId { family, variant }` in `src/domain/theme.rs` (or `src/ui/theme.rs` re-exported — placing pure `ThemeFamily`, `ThemeVariant`, `ThemeId` in `src/domain/theme.rs` keeps `AppState` completely decoupled from `ratatui::style::Color` in `src/app/`). In `src/ui/theme.rs`, resolve `ThemeId -> ThemePalette` (a `const` struct of semantic `Color` tokens) and expose semantic `Style` helper methods on `&ThemePalette` (e.g., `palette.rounded_block(...)`, `palette.highlight_focused()`, `palette.surface_style()`, `palette.hover_style()`, `palette.active_press_style()`, `palette.animation_accent()`).
- **Rationale**: Keeping `ThemeId` in `src/domain/theme.rs` strictly upholds Constitution Principle III (Elm-Style TEA: `src/app/` and `src/domain/` remain 100% pure and independent of `ratatui` rendering). Threading `&ThemePalette` (resolved once per frame at the top of `src/ui/mod.rs` from `state.active_theme`) into every UI view ensures zero global mutable state, deterministic headless rendering tests, and 100% token consistency.
- **Alternatives considered**:
  - *Global `RwLock` / `AtomicU8` theme singleton in `src/ui/theme.rs`*: Rejected because global mutable state violates pure Elm `view(frame, &AppState)` and causes race conditions in parallel `cargo nextest run` tests.

## Decision 3: Theme Picker Modal & Live Preview State Machine

- **Decision**: Add `ModalState::ThemePicker { previous: ThemeId, cursor_family: ThemeFamily, cursor_variant: ThemeVariant }` in `src/app/state.rs` and `Action::OpenThemePicker` plus modal navigation handling in `src/app/modal_update.rs`:
  - Pressing `t` (when no modal is open and not in filter input mode) opens `ModalState::ThemePicker` initialized to `state.theme`, storing `previous = state.theme`.
  - `↑`/`↓` (`j`/`k`) cycles `cursor_family` across `[GitHub, GruvBox]` (wrapping) and immediately updates `state.theme` for live preview.
  - `←`/`→` (`h`/`l`) toggles `cursor_variant` between `Dark` and `Light` and immediately updates `state.theme` for live preview.
  - `Enter` confirms the selection (closes modal, keeps `state.theme`, optionally shows a brief status toast).
  - `Esc` cancels (closes modal and restores `state.theme = previous`).
- **Rationale**: Updating `state.theme` directly on cursor movement provides instant, single-frame live preview across the entire background TUI while `previous` guarantees clean, atomic rollback on `Esc`. Zero extra rendering branches needed in background panes.
- **Alternatives considered**:
  - *Computing preview theme only inside `ui::render`*: Rejected because keeping `state.theme` as the single source of truth simplifies rendering and makes live preview directly unit-testable in pure `update()` tests.

## Decision 4: Session-Only Scope (Zero Disk Writes)

- **Decision**: `AppState::default()` initializes `theme: ThemeId::default()` (`ThemeFamily::GitHub`, `ThemeVariant::Dark`). No config file is read or written.
- **Rationale**: Matches Clarification 3 and Constitution Principle II (zero local persistence files, zero new dependencies).
- **Alternatives considered**:
  - *XDG config file*: Explicitly deferred by the user in Clarification 3.

# Implementation Plan: Help Modal & README Alignment

**Branch**: `feat/help-modal-readme-alignment` | **Date**: 2026-12-24 | **Spec**: [spec.md](./spec.md)
**Input**: Feature specification from `specs/022-help-modal-readme-alignment/spec.md`

## Summary

Align the in-app Help modal (`src/ui/modal/help.rs`) and `README.md` (`## Keybindings`) so both share identical section titles (`Navigation`, `Mouse`, `Star Lists`, `Sort & Order`, `Utilities`), compact single-column row grouping (`[ / ] · { / } · |` on one row), a concise case-insensitivity note (`Single-letter shortcuts are case-insensitive.`) balanced with the row widths below, compact Unicode arrow notation (`↑`/`↓`, `←`/`→`) with OS-aware reorder modifiers (`Opt+↑/↓` on macOS, `Alt+↑/↓` on Linux/Windows), and zero drift against `src/input.rs`. Keep vertical scrolling and scroll clamping via `render_scrollable_modal_with_hints` for shorter terminals.

## Technical Context

**Language/Version**: Rust 1.88+ (2024 edition)
**Primary Dependencies**: `ratatui`, `crossterm` (no new dependencies)
**Storage**: N/A (pure static in-memory view definitions)
**Testing**: `cargo nextest run` (unit & `TestBackend` render tests)
**Target Platform**: macOS, Linux, Windows UTF-8 TrueColor terminals
**Project Type**: Pure TUI CLI (`gh-starry`)
**Performance Goals**: Zero-allocation static section metadata; sub-millisecond pure render
**Constraints**: `clippy::pedantic`, `#![deny(clippy::unwrap_used, clippy::expect_used)]` in non-test code; pure TEA rendering (no I/O, no panics at any terminal size)
**Scale/Scope**: 4 files touched (`src/ui/modal/help.rs`, `src/ui/modal/mod.rs`, `src/ui/theme.rs`, `README.md`) + unit/render tests

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Idiomatic, Panic-Free Rust**: PASS — Pure `saturating_*` arithmetic and `Option`/`unwrap_or` only; zero `unwrap()`/`expect()` in non-test code; `clippy::pedantic` clean.
- **II. Lean Footprint & Single Source of Truth**: PASS — Zero new dependencies; no local state or CLI workflow changes.
- **III. Elm-Style Testable Architecture (TEA)**: PASS — Help modal remains a pure `render(frame, scroll, palette)` function driven solely by `AppState` and `ThemePalette`; 100% unit-testable with `ratatui::backend::TestBackend`.
- **IV. Safe, Transparent GitHub Mutations**: PASS — Read-only UI modal; no GitHub mutations.
- **V. Mandatory Quality Gates**: PASS — All four gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) will be verified before completion.

## Project Structure

### Documentation (this feature)

```text
specs/022-help-modal-readme-alignment/
├── plan.md              # This file
├── research.md          # Keybinding/mouse audit & two-column width math
├── data-model.md        # HelpSection / HelpEntry & column-pair layout model
├── quickstart.md        # Validation scenarios & quality gate commands
├── checklists/
│   └── requirements.md  # Spec quality checklist (16/16 passing)
└── tasks.md             # Phase 2 output (/speckit-tasks)
```

### Source Code (repository root)

```text
README.md                # Align Keybindings table (add ←/→ alongside h/l, verify mouse & wording)
src/ui/theme.rs          # Update format_reorder_help_keys() to "Opt+↑/↓" / "Alt+↑/↓"
src/ui/modal/help.rs     # Align sections/entries, add case-insensitivity note, adaptive 2-col / 1-col builder
src/ui/modal/mod.rs      # Pass viewport width into help::build_help_lines() in active_modal_hit_rect() + update Help modal tests
```

## Design Details

### 1. Canonical Sections & Entries (Zero Drift with `src/input.rs` & `README.md`)

Introductory note line (muted style):
`Single-letter shortcuts are case-insensitive.`

| Section | Keys | Description | Verified in `src/input.rs` |
|---|---|---|---|
| **Navigation** | `j/k, ↑/↓` | `Move selection up / down` | `Char('j')\|Down`, `Char('k')\|Up` |
| | `PgUp/Dn, ^u/^d` | `Jump one visible page` | `PageUp`, `PageDown`, `Ctrl+u/d` |
| | `Tab, h/l, ←/→` | `Switch focus (Lists / Repos)` | `Tab`, `Char('h')\|Left`, `Char('l')\|Right` |
| | `[ / ] · { / } · \|` | `Resize: sidebar · details · reset` | `[`, `]`, `{`, `}`, `\|` |
| | `Enter / i` | `Open Details modal` | `Enter`, `Char('i')` |
| | `/ · Esc` | `Fuzzy filter · clear filter / selection` | `Char('/')`, `Esc` |
| **Mouse** | `Click / Wheel` | `Focus & select rows, scroll panes/modals` | `map_left_click`, `map_scroll` |
| | `Shift/Opt + Drag` | `Native terminal text selection` | Terminal native bypass |
| **Star Lists** | `n / c / d` | `Create / Edit / Delete list (Lists pane)` | `n`, `c`, `d` when `PaneFocus::Lists` |
| | `Space / m` | `Multi-select repos / Manage Lists modal` | `Char(' ')`, `Char('m')` |
| **Sort & Order** | `s / v` | `Sort Picker / Reverse order (staged)` | `Char('s')`, `Char('v')` |
| | `Opt+↑/↓` *(macOS)* / `Alt+↑/↓` | `Move repo up / down (staged)` | `Alt+Up`, `Alt+Down` |
| | `z / p` | `Reset order / Push order to GitHub` | `Char('z')`, `Char('p')` |
| **Utilities** | `a / t` | `Switch Account / Theme Picker` | `Char('a')`, `Char('t')` |
| | `e / o / r` | `Export / Open in browser / Sync` | `Char('e')`, `Char('o')`, `Char('r')` |
| | `? / q` | `Help / Quit (Ctrl+C force-quits)` | `Char('?')`, `Char('q')`, `Ctrl+C` |

### 2. Single Compact Column Layout

- Render the concise muted intro line (`Single-letter shortcuts are case-insensitive.`, 45 chars — well within the 61-char max row width), a blank separator line, and all 5 canonical sections in a single compact column.
- Rely on `render_scrollable_modal_with_hints` for vertical scrolling, scroll cues, and scroll clamping on shorter terminals, keeping `help::build_help_lines(palette)` simple and identical between `render_help_modal` and `active_modal_geometry`.

## Complexity Tracking

No constitution violations; no extra complexity beyond a pure helper function in `src/ui/modal/help.rs`.

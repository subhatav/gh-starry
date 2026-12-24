# Implementation Plan: Status Bar Coordination & Spurious Feedback Fixes

**Branch**: `fix/status-bar-and-reorder-coordination` | **Date**: 2026-12-24 | **Spec**: [spec.md](spec.md)  
**Input**: Feature specification from `specs/020-status-bar-reorder-coordination/spec.md`

## Summary

Enforce the **Hybrid ownership model** for status indicators and eliminate all spurious transient action pulses on no-op or out-of-context keystrokes:

1. **Status Bar Ownership (`src/ui/header.rs`)**: Remove the duplicated list-scoped persistent mode pills (`● N SELECTED`, `● UNSAVED ORDER`, `● FILTERED`) from the top status bar's idle fallback. The top status bar exclusively renders transient feedback (`SyncStatus::Syncing`, `Toast`, `action_pulse`, idle `READY`) and global `SyncStatus::Error`. The Repositories pane bottom-left border (`src/ui/repos_pane.rs`) remains the single owner of list-scoped persistent state (`*unsaved`, sort badge, `[/filter]`, `[N selected]`).
2. **Guarded Action Pulses (`src/app/update.rs`, `src/app/modal_update.rs`)**: Change `move_selected_repo`, `reverse_active_list_order`, and `reset_active_list_order` to return `bool` indicating whether state actually mutated, and only call `state.animation.trigger_pulse(...)` when `true`. Guard `FilterConfirm` and `ClearFilter` pulses on non-empty filter state. Move `SORT` and `THEME` pulses from modal-open (`OpenSortPicker` / `OpenThemePicker`) to modal-confirm in `src/app/modal_update.rs` when a selection is actually applied.
3. **3-Tier Casing & Badge Normalization (`src/ui/header.rs`, `src/ui/repos_pane.rs`, `src/domain/sort.rs`, `src/app/update.rs`, `src/app/modal_update.rs`, `src/app/state.rs`)**: Enforce ALL CAPS for short top-bar mode tags & action pulses; Sentence case for descriptive toasts, spinner progress, and errors; Title Case + spaced ` -> ` arrows for pane-border badges (`*Unsaved`, `[N Selected]`, `Name A -> Z`, `Name Z -> A`, `Lang A -> Z`, `Lang Z -> A`).
4. **Toast TTL & Pulse Coordination (`src/app/state.rs`, `src/app/update.rs`)**: Add `remaining_ticks: u8` (`15` for `Info`/`Success`, `25` for `Error`) and `Toast::tick(&mut self) -> bool` to `Toast`, decrement/auto-clear `state.toast` on `Action::Tick`, and clear stale `state.toast` when pulse-only actions (`MOVED`, `FILTERED`, `FILTER CLEARED`) fire.

## Pitfalls & Risk Mitigation

- **Existing test assertions**: `src/ui/header.rs` (`header_renders_mode_badges_for_selection_and_unsaved_order`), `src/ui/repos_pane.rs` (`Stars ↓ *unsaved`, `[1 selected]`), `src/domain/sort.rs` (`Name A→Z` / `Lang A→Z`), and `src/app/update.rs` (modal-open / no-op pulse tests) assert legacy strings/behavior and MUST be updated explicitly.
- **Narrow-terminal width impact**: Changing `Name A→Z` (8 cols) to `Name A -> Z` (11 cols) adds 3 display columns on the bottom-left border; `repos_pane.rs` already computes `available_right` dynamically via `saturating_sub` for `format_page_indicator`, and a narrow-width unit test will verify zero panic or corruption.
- **Dead-code lints under `clippy::pedantic`**: Removing mode pills from `src/ui/header.rs` may leave `unsaved_badge` / `selection_badge` in `src/ui/theme.rs` unreferenced; T008 audits and resolves any dead-code warnings cleanly.

## Technical Context

**Language/Version**: Rust (Edition 2024, MSRV per `Cargo.toml`)  
**Primary Dependencies**: `ratatui`, `crossterm`, `tokio` (no new dependencies)  
**Storage**: N/A (in-memory TEA `AppState`; GitHub.com single source of truth)  
**Testing**: `cargo nextest run` (unit tests in `src/ui/header.rs`, `src/ui/repos_pane.rs`, `src/app/update.rs`, `src/app/modal_update.rs`)  
**Target Platform**: Cross-platform terminal TUI (macOS / Linux)  
**Project Type**: Single Rust binary (`gh-starry`)  
**Constraints**: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`

## Constitution Check

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Idiomatic, Panic-Free Rust | PASS | Pure `bool` returns and rendering cleanup; zero `unwrap`/`expect` in non-test code. |
| II. Lean Footprint & Single Source of Truth | PASS | Zero new dependencies, no local storage. |
| III. Elm-Style Testable Architecture (TEA) | PASS | All changes stay strictly within pure `update()` and pure `view()` (`header.rs`), 100% unit-testable without a TTY. |
| IV. Safe, Transparent GitHub Mutations | PASS | No changes to GitHub GraphQL mutation or push-confirm flows. |
| V. Mandatory Quality Gates | PASS | All 4 gates (`fmt`, `clippy`, `nextest`, `machete`) required before completion. |

## Project Structure

### Documentation (this feature)

```text
specs/020-status-bar-reorder-coordination/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/
│   └── requirements.md
└── tasks.md
```

### Source Code (affected files)

```text
src/
├── ui/
│   ├── header.rs         # Remove duplicate list-scoped mode pills from idle fallback; update header unit tests
│   └── repos_pane.rs     # Verify existing bottom-left persistent badges remain intact (no duplication)
└── app/
    ├── update.rs         # Guard MOVED, REORDERED, RESET, FILTERED, FILTER CLEARED pulses; remove modal-open SORT/THEME pulses
    └── modal_update.rs   # Trigger SORT and THEME pulses only on modal confirmation when state changes
```

## Complexity Tracking

No constitution violations or architectural complexity additions.

# Quickstart & Validation Guide: Unified Star List Modals & Compact Resizable Repo Detail Modal

## Prerequisites
- Rust toolchain (`cargo`, `rustfmt`, `clippy`)
- `cargo-nextest` and `cargo-machete` installed
- Active branch: `feat/list-modals-and-repo-detail-polish`

## Automated Verification Gates
Run all four mandatory constitution quality gates:
```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo machete
```

## Functional Validation Scenarios (Unit + TUI TestBackend)
1. **Unified Create / Edit Star List Form**:
   - Focus Lists pane, press `n` -> `ModalState::ListForm { mode: Create, .. }` opens with Name, Description, Privacy (Public default).
   - Cycle fields with `Tab` / `Shift+Tab`, toggle Privacy with `Space`, submit empty name -> inline validation error, no `Effect`.
   - Submit valid name + description + Private -> emits `Effect::CreateList { name, description: Some(..), is_private: true }`.
   - Focus a Star List, press `c` -> `ModalState::ListForm { mode: Edit { list_id }, .. }` opens pre-populated with identical layout and controls.
2. **List Details Modal**:
   - Focus a Star List, press `i` or `Enter` -> `ModalState::ListDetail` renders full name, description (or muted placeholder), privacy status, and repo count.
   - Focus "All Starred", press `i` or `Enter` -> renders concise read-only summary ("All Starred", "All your starred GitHub repositories", total starred count).
   - Scroll long description with `j`/`k`/`Up`/`Down`; close with `Esc`/`q`/`Enter`.
3. **Compact Resizable Repo Details Modal (No Topics)**:
   - Focus a repository with topics, press `i` or `Enter` -> opens at ~58% width with compact content-fit height; rendered buffer contains zero topic badges/lines.
   - Press `]` / `[` to widen/narrow, `+` (`=`) / `-` to grow/shrink, `0` to reset to compact default.
   - Render at `40×12` and `200×60` at min/max extremes -> zero panics, strictly clamped within terminal bounds.

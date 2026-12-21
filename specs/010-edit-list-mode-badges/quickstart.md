# Quickstart Validation Guide: Full Star List Editing, macOS-Friendly Shortcuts, and Top-Bar Mode Badges

**Feature**: `specs/010-edit-list-mode-badges/spec.md`  
**Branch**: `feat/edit-list-and-mode-badges`

## Prerequisites

- Rust toolchain (`cargo`, `rustfmt`, `clippy`)
- `cargo-nextest` and `cargo-machete`

## Automated Validation Commands

Run all 4 mandatory Constitution V quality gates:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo machete
```

## Targeted Verification Scenarios

1. **Full Edit List Modal (`c`)**:
   - Focus a Star List in the Lists pane and press `c`.
   - Verify Name, Description, and Private/Public fields are pre-populated.
   - Navigate with `Tab` / `Shift+Tab` / `Up` / `Down`, edit Name & Description, toggle Privacy with `Space`, and submit with `Enter`.
   - Verify empty Name shows validation error and does not emit an API effect.
2. **macOS Keybinding Labels & Universal Pagination**:
   - On macOS, verify Bottom Ribbon and Help modal (`?`) display `Opt+↑/↓` (and `Opt+Up / Opt+Dn`), with zero `Alt+` strings.
   - Press `Ctrl+d` / `Ctrl+u` in the repository list and in scrollable modals (Help, Repo Detail, Assign Lists) and verify page-down / page-up behavior matches `PgDn` / `PgUp`.
3. **Top-Bar Mode Badges & De-crowded Bottom Ribbon**:
   - Select 1+ repos (`Space`) → verify `● N SELECTED` pill appears in Top Header Bar and bottom ribbon shows `[m] Assign`, `[Esc] Clear`, and `[Enter/i] Detail`.
   - Reorder a repo in a Star List (`Opt+↑/↓` / `Alt+↑/↓`) → verify `● UNSAVED ORDER` pill appears in Top Header Bar and bottom ribbon shows `[p] Push`, `[u] Undo`, and `[Enter/i] Detail`.
   - Activate both modes simultaneously → verify both pills render cleanly in Top Header Bar across 80-col and 120-col `TestBackend` viewports.

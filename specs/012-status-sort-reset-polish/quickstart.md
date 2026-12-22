# Quickstart Validation Guide

## Automated Quality Gates

Run all four mandatory quality gates from the repository root:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo machete
```

## Functional Verification Scenarios

1. **Unified Status Messages**:
   - Inspect `src/ui/header.rs` tests verifying Loading/Saving, Syncing, Info, Success, and Error states render without `[` or `]` wrappers and with consistent semantic prefixes.
   - Verify no `Toast::info`/`Toast::success`/`Toast::error` call site ends with a trailing `.`.
2. **Explicit Sort & Reverse Feedback**:
   - Open a user Star List -> Repos pane title shows `GitHub Order`.
   - Press `s`, pick `Name (A -> Z)` -> title updates to `Name (A -> Z)`, header shows `Sorted by Name (A -> Z)`.
   - Press `v` (Reverse) -> title updates to `Name (Z -> A)`, header shows `Sorted by Name (Z -> A)`.
   - Press `v` again -> title returns to `Name (A -> Z)`, header shows `Sorted by Name (A -> Z)`.
   - Manually reorder with `Alt+Up`/`Alt+Down` -> title shows `Custom`; press `v` -> `Custom (reversed)`.
3. **Reset Action & Keybinding**:
   - Stage an order change -> bottom ribbon shows `[z] Reset` (not `[u] Undo`).
   - Open Help modal (`?`) -> shows `z / p` for `Reset staged order / Push order to GitHub.com`, and `r` remains `Refresh`.
   - Press `z` -> staged order is discarded, title returns to `GitHub Order`, header shows `Reset order for "<list>"`.
   - Press `r` -> triggers Refresh/Sync without collision.

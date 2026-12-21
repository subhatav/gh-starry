# Quickstart Validation: Sorting and Reordering Star Lists on GitHub.com

**Feature**: `003-sort-reorder-push` | **Date**: 2026-12-20

## 1. Run Mandatory Quality Gates (Offline, No Terminal Required)

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo machete
```

**Expected**: All four commands exit `0` with zero warnings and zero unused dependencies, including
all `src/domain/sort.rs` minimal-diff and sorting unit tests.

## 2. End-to-End TUI Verification (`cargo run`)

1. Select a user Star List in the Lists pane, press `Tab` to focus Repos pane.
2. Press `s` to open Sort Picker -> choose `Stars`, `Updated`, `Name`, `Language`, or `Starred Date`
   -> verify `*` appears in sidebar and `*unsaved order` in Repos pane header.
3. Press `S` to reverse, `J`/`K` to manually move repos, and `u` to undo back to synced order.
4. Stage a small reorder, press `P` -> verify Confirm Push modal shows exact moves, `2 * moves` API
   calls, and remaining rate limit -> press `Enter` -> watch live progress bar complete -> verify
   dirty indicator clears and success toast appears.
5. Stage a reorder and press `q` -> verify Confirm Quit warning modal appears.

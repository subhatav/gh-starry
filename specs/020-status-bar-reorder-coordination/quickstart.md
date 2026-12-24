# Quickstart Validation: Status Bar Coordination & Spurious Feedback Fixes

## Automated Verification

Run all four constitution quality gates from the repository root:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo machete
```

## Targeted Unit Test Verification

1. **Header ownership tests (`src/ui/header.rs`)**:
   - With `selected_repo_ids` non-empty, `staged_orders` dirty, and `filter_query` non-empty, verify the top status bar renders idle `READY` (not `● UNSAVED ORDER`, `● N SELECTED`, or `● FILTERED`).
   - Verify `SyncStatus::Syncing`, `Toast`, `action_pulse`, and `SyncStatus::Error` still render in priority order.
2. **Spurious pulse tests (`src/app/update.rs`, `src/app/modal_update.rs`)**:
   - `MoveRepoUp` / `MoveRepoDown` while `focus == PaneFocus::Lists` or `PaneFocus::Views` → `action_pulse_ticks == 0`.
   - `MoveRepoUp` at index 0 / `MoveRepoDown` at last index → `action_pulse_ticks == 0`.
   - `MoveRepoDown` on valid user Star List repo → `action_pulse_ticks > 0` with `"MOVED"`.
   - `ReverseOrder` on All Stars or `< 2` repos → `action_pulse_ticks == 0`.
   - `ResetOrder` on already-synced list → `action_pulse_ticks == 0`.
   - `ClearFilter` when filter is already empty → `action_pulse_ticks == 0`.
   - `OpenSortPicker` / `OpenThemePicker` followed by cancel → `action_pulse_ticks == 0`.

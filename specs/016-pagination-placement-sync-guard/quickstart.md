# Quickstart Validation Guide: Right-Pane Pagination Placement & Sync Mutation Guard

**Feature**: `016-pagination-placement-sync-guard`

## Automated Verification

Run all four mandatory quality gates from the repository root:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo machete
```

## Targeted Test Scenarios

1. **Right-pane bottom-right pagination**:
   - Render `repos_pane` with 30 repos and 10 visible rows; assert top border contains only the title/count (no `Page`), and bottom border contains `Page 2/3 · 11-20 of 30` right-aligned.
   - Render with active bottom-left badges (`[Sort: ...]`, `[/filter]`, `[2 selected]`) at standard and narrow widths; assert badges and pagination never overlap and pagination degrades gracefully.
2. **Sync mutation guard (`update.rs`)**:
   - Set `state.sync_status = SyncStatus::Loading` and dispatch every blocked mutation action (`OpenCreateListModal`, `OpenEditListModal`, `OpenDeleteListModal`, `OpenManageListsModal`, `OpenSortPicker`, `OpenPushConfirm`, `ReverseOrder`, `MoveRepoDown`, `MoveRepoUp`, `ResetOrder`).
   - Assert `state.modal.is_none()`, no staged reorder state changes, `effects.is_empty()`, and `state.toast` contains the informational sync-in-progress message.
   - Assert read-only actions (`MoveDown`, `ToggleFocus`, `ToggleHelp`, `Quit`) still work during `SyncStatus::Loading`.
   - Transition `state.sync_status = SyncStatus::Idle` and verify `OpenCreateListModal` opens normally.
3. **Two-state Sync UX (`modal/mod.rs`, `lists_pane.rs`, `repos_pane.rs`, `detail_pane.rs`, `mod.rs`)**:
   - **First load (`SyncStatus::Loading` with `lists.is_empty() && repos.is_empty()`)**: Render full UI; assert centered Sync modal displays sync progress/message, background panes (`Lists`, `Repos`, `Details`) contain no empty-state prompts (`"No lists yet. Press 'n' to create one."`, `"No repositories in this view."`, `"No repository selected."`) and no duplicated `"Syncing..."` text.
   - **Manual refresh (`SyncStatus::Loading` with data loaded)**: Render full UI; assert no Sync modal covers the panes, sync status appears in header bar only, and `RibbonContext::from_state(&state) == RibbonContext::Syncing` hides mutation hints (`New`, `Edit`, `Delete`, `Lists`, `Push`, `Sort`, `Reverse`, `Reset`) while preserving `[?] Help` and `[q] Quit`.

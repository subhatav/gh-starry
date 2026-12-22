# Research & Design Decisions: Right-Pane Pagination Placement & Sync Mutation Guard

**Feature**: `016-pagination-placement-sync-guard`  
**Date**: 2026-12-22

## Decision 1: Bottom-Right Pagination Width Calculation in `repos_pane.rs`

- **Decision**: Compute `available_right` for `format_page_indicator(&page_info, available_right)` using `area.width`, subtracting the rendered character width of the bottom-left badges (`joined.chars().count() + 2` when non-empty, else `0`) and border/corner padding (`4` columns), then attach the indicator via `block.title_bottom(Line::from(format!(" {indicator} ")).right_aligned())`.
- **Rationale**: Previously, `available_right` subtracted `active_title.chars().count()` because pagination shared the top border with the title. Moving pagination to the bottom border means it now shares horizontal space with `bottom_badges` (`[Sort: ...]`, `[/filter]`, `[N selected]`). Subtracting the bottom-left badge width guarantees the two never overlap at any terminal width and reuses the existing tiered fallback (`Page 1/4 · 1-25 of 92` → `P1/4 · 1-25/92` → `P1/4` → `1/4` → `None`).
- **Alternatives considered**:
  - Always using full pane width: rejected because narrow terminals with active sort/filter/selection badges would cause bottom-left and bottom-right titles to collide.
  - Truncating bottom-left badges instead: rejected because `format_page_indicator` already implements graceful multi-tier compaction.

## Decision 2: Centralized Sync Mutation Guard in `src/app/update.rs`

- **Decision**: Introduce a small pure helper `fn block_if_syncing(state: &mut AppState) -> bool` (or inline guard) in `src/app/update.rs` that checks `state.sync_status == SyncStatus::Loading`. When true, it sets `state.toast = Some(Toast::info("Sync in progress — mutations are disabled until sync finishes"))` and returns `true`, causing the handler to return `Vec::new()` with no modal opened and no state mutated. Apply this guard to:
  - Modal openers: `OpenCreateListModal`, `OpenEditListModal`, `OpenDeleteListModal`, `OpenManageListsModal`, `OpenSortPicker`, `OpenPushConfirm`
  - Direct reorder/staging mutations: `ReverseOrder`, `MoveRepoDown`, `MoveRepoUp`, `ResetOrder`
  - Defensive confirmation guard: `ModalConfirm` when the active modal is a mutating modal (`CreateList`, `EditList`, `DeleteList`, `ManageLists`, `SortPicker`, `ConfirmPush`)
- **Rationale**: Centralizing the check and toast message in `update.rs` guarantees 100% consistency across all mutation entry points, preserves pure Elm-style testability, and ensures no remote mutation `Effect` can ever be emitted while `SyncStatus::Loading` is active.
- **Alternatives considered**:
  - Blocking keybindings in `src/input.rs`: rejected because `input.rs` should remain a stateless key-to-`Action` mapper; business rules belong in `update.rs` per Constitution Principle III.

## Decision 3: Lists Pane Empty-State Placeholder During Sync

- **Decision**: In `src/ui/lists_pane.rs`, when `state.lists.is_empty()`, branch on `state.sync_status == SyncStatus::Loading`: render `"Syncing Star Lists..."` while loading, and keep `"No lists yet. Press 'n' to create one."` when idle/error.
- **Rationale**: Prevents showing a misleading `'n'` create-list prompt during startup or manual sync when `n` is blocked, matching the existing pattern in `repos_pane.rs`.
- **Alternatives considered**:
  - Leaving the Lists pane blank during sync: rejected because an explicit syncing placeholder communicates active progress clearly.

## Decision 4: Dedicated `RibbonContext::Syncing` in `src/ui/detail_pane.rs`

- **Decision**: Add a `Syncing` variant to `RibbonContext` and check `state.sync_status == SyncStatus::Loading` first in `RibbonContext::from_state(state)` (highest priority for main-view footer). Define `SYNCING_ITEMS` containing only read-only actions available during sync (e.g., `[j/k] Navigate`, `[Tab] Pane`, `[q] Quit`, with the standard trailing `[?] Help`).
- **Rationale**: `detail_pane.rs` already derives the bottom ribbon purely from `RibbonContext::from_state(state)`. Adding a `Syncing` variant cleanly hides all mutation hints (`n New`, `c Edit`, `d Delete`, `m Lists`, `p Push`, `s Sort`, `v Reverse`, `z Reset`, reorder keys) without scattering `if syncing` checks across every ribbon slice.
- **Alternatives considered**:
  - Filtering individual `RibbonItem`s dynamically: rejected because a dedicated static slice is simpler, zero-allocation, and matches the existing `RibbonContext` design.

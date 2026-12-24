# Data Model: Status Bar Coordination & Spurious Feedback Fixes

No new persistent entities or external schemas are introduced. This feature refines the presentation ownership and state-transition invariants of existing `AppState` fields:

## UI Indicator Ownership Contract

| Indicator | Source Field(s) on `AppState` | Owner Component | Top Status Bar? |
|-----------|-------------------------------|-----------------|-----------------|
| Unsaved list order | `active_list_is_dirty()` | `src/ui/repos_pane.rs` (`*unsaved`) | **No** |
| Active sort order | `active_list_order_state()` | `src/ui/repos_pane.rs` (sort badge) | **No** |
| Active filter query | `filter_query`, `filter_editing` | `src/ui/repos_pane.rs` (`[/query]`) | **No** |
| Multi-select count | `selected_repo_ids` | `src/ui/repos_pane.rs` (`[N selected]`) | **No** |
| Active sync progress | `sync_status == SyncStatus::Syncing`, `sync_progress` | `src/ui/header.rs` (Priority 1) | **Yes** |
| Transient toast | `toast: Option<Toast>` | `src/ui/header.rs` (Priority 2) | **Yes** |
| Transient action pulse | `animation.action_pulse_ticks > 0`, `animation.active_action_label` | `src/ui/header.rs` (Priority 3) | **Yes** |
| Global sync error | `sync_status == SyncStatus::Error(msg)` | `src/ui/header.rs` (Priority 4) | **Yes** |
| Idle ready state | Fallback when none of Priority 1–4 active | `src/ui/header.rs` (Priority 5) | **Yes** |

## Action Pulse Transition Invariants

- `move_selected_repo(state, move_down) -> bool`: returns `true` iff `state.focus == PaneFocus::Repos`, filter is empty, active view is a user Star List, and `swap_adjacent` swapped two repositories.
- `reverse_active_list_order(state) -> bool`: returns `true` iff active view is a user Star List with `order.len() >= 2`.
- `reset_active_list_order(state) -> bool`: returns `true` iff active view is a user Star List and `cleared_order || cleared_state`.
- `FilterConfirm`: triggers `"FILTERED"` iff `!state.filter_query.trim().is_empty()`.
- `ClearFilter`: triggers `"FILTER CLEARED"` iff `!was_empty`.
- `SortPicker` confirm: triggers `"SORT"` iff sort is applied.
- `ThemePicker` confirm: triggers `"THEME"` iff confirmed theme differs from `previous`.

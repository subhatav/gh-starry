# Phase 0 Research: Unified Status Messaging, Explicit Sort/Reverse Feedback, and Reset Action Rename

## Decision 1: Unified Header Status Formatting

- **Decision**: Introduce a single pure status-rendering helper in `src/ui/header.rs` (e.g., `render_status_line(kind, text)`) used by all 4 header status states: `mutation_in_flight` (Loading), `SyncStatus::Loading` (Loading), `state.toast` (Info / Success / Error), and `SyncStatus::Error` (Error). Normalize `Toast` construction in `src/app/state.rs` (trim trailing `.` unless ellipsis `...`) and audit all call sites in `src/app/update.rs` and `src/app/modal_update.rs` to remove trailing periods at source.
- **Visual Convention**:
  - Loading / Saving / Syncing: `{spinner} {text}` in `theme::loading_style()` (no `[...]`)
  - Info: `● {text}` in `theme::loading_style()` (no `[...]`)
  - Success: `+ {text}` or ` {text}` -> use clean Unicode `●` / `+` / `×` or `` / `` — wait: note ASCII/Unicode glyph check: `` and `` are standard text symbols (not emoji), `●` is already used in `header.rs` (`● UNSAVED ORDER`). Specifically:
    - Loading: `{spinner} {text}`
    - Info: `● {text}`
    - Success: ` {text}`
    - Error: ` {text}`
- **Rationale**: Eliminates the inconsistency where `[Saving...]`, `[toast]`, and `[Error: ...]` had square brackets while `{spinner} Syncing...` did not, and guarantees zero trailing periods across all call sites.
- **Alternatives considered**: Pill badges with background fill for all toasts (rejected: visually competes with `● SELECTED` and `● UNSAVED ORDER` mode badges).

## Decision 2: Explicit Active Sort & Reverse Order Model

- **Decision**: Add `ListOrderState` in `src/domain/sort.rs`:
  ```rust
  #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
  pub enum ListOrderState {
      #[default]
      GitHubOrder,
      GitHubOrderReversed,
      Sorted { mode: SortMode, reversed: bool },
      Custom { reversed: bool },
  }
  ```
  Store `pub list_orders: HashMap<String, ListOrderState>` in `AppState` (keyed by Star List ID).
  - `SortMode::reversed_label(self) -> &'static str`:
    - `Stars` -> `"Stars (ascending)"`
    - `Updated` -> `"Updated (oldest first)"`
    - `Name` -> `"Name (Z -> A)"`
    - `Language` -> `"Language (Z -> A)"`
    - `StarredAt` -> `"Starred Date (oldest first)"`
  - `ListOrderState::label(self) -> &'static str`:
    - `GitHubOrder` -> `"GitHub Order"`
    - `GitHubOrderReversed` -> `"GitHub Order (reversed)"`
    - `Sorted { mode, reversed: false }` -> `mode.label()`
    - `Sorted { mode, reversed: true }` -> `mode.reversed_label()`
    - `Custom { reversed: false }` -> `"Custom"`
    - `Custom { reversed: true }` -> `"Custom (reversed)"`
  - `ListOrderState::toggle_reverse(self) -> Self` toggles each variant cleanly.
  - Display the active order label in the Repos pane title bar (`src/ui/repos_pane.rs`) as `· {order_label}` (for user Star Lists, showing `GitHub Order` by default and updating live on sort, reverse, manual move, reset, and push; for virtual views `All Stars` and `Uncategorized`, showing `· Starred Date (newest first)` or `· GitHub Order` — specifically `GitHub Order` since virtual views display GitHub's returned order).
  - On `ReverseOrder`: toggle `ListOrderState`, update `list_orders`, and emit `Toast::info(format!("Sorted by {}", next_order.label()))` (or `"Order: GitHub Order (reversed)"` — using `Sorted by {}` for `Sorted` modes, e.g., `Sorted by Name (Z -> A)`, and `Order: GitHub Order (reversed)` / `Order: GitHub Order` / `Order: Custom (reversed)` or uniformly `Sorted by ...`; wait: FR-007 says `Sorted by Name (Z -> A)` for sort modes, and `Order: GitHub Order (reversed)` or `Sorted by GitHub Order (reversed)` — `Order: {}` for non-sort modes or `Sorted by {}` for `Sorted` modes is super natural and readable!).
- **Rationale**: Pure `Copy` enum in `src/domain/sort.rs` with `&'static str` labels means zero allocations in `view()`, 100% unit-testable transitions, and complete clarity before and after every Reverse press.
- **Alternatives considered**: Storing a `String` label in `AppState` (rejected: brittle string manipulation on reverse and unnecessary heap allocations).

## Decision 3: Rename Undo -> Reset and Bind to `z`

- **Decision**: Rename `Action::UndoOrder` -> `Action::ResetOrder` and `undo_active_list_order` -> `reset_active_list_order`. Bind `KeyCode::Char('z')` (case-insensitively normalized to `'z'`) -> `Action::ResetOrder` in `src/main.rs`. Update `src/ui/detail_pane.rs` (`[z] Reset`), `src/ui/modal.rs` (Help modal), `src/app/update.rs` (status message `Reset order for "{name}"`), and `README.md`.
- **Rationale**: Confirmed by user in Clarify (`z` is unused in normal mode, Caps Lock safe, and does not collide with `r` Refresh).

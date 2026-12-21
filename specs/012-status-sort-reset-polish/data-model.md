# Data Model: Unified Status Messaging, Explicit Sort/Reverse Feedback, and Reset Action Rename

## Domain Types (`src/domain/sort.rs`)

### `SortMode` (extended)
Existing variants: `Stars`, `Updated`, `Name`, `Language`, `StarredAt`.
- `label(self) -> &'static str` (existing):
  - `Stars` => `"Stars (descending)"`
  - `Updated` => `"Updated (newest first)"`
  - `Name` => `"Name (A -> Z)"`
  - `Language` => `"Language (A -> Z)"`
  - `StarredAt` => `"Starred Date (newest first)"`
- `reversed_label(self) -> &'static str` (new):
  - `Stars` => `"Stars (ascending)"`
  - `Updated` => `"Updated (oldest first)"`
  - `Name` => `"Name (Z -> A)"`
  - `Language` => `"Language (Z -> A)"`
  - `StarredAt` => `"Starred Date (oldest first)"`

### `ListOrderState` (new, `Copy`, `Default`)
Represents the active ordering semantics for a Star List:
- `GitHubOrder` (default) -> `"GitHub Order"`
- `GitHubOrderReversed` -> `"GitHub Order (reversed)"`
- `Sorted { mode: SortMode, reversed: bool }` -> `mode.label()` or `mode.reversed_label()`
- `Custom { reversed: bool }` -> `"Custom"` or `"Custom (reversed)"`

#### State Transitions
| Event | Previous State | Next State | Status Message |
|-------|---------------|------------|----------------|
| Initial / Sync / Push / Reset | Any | `GitHubOrder` (removed from map) | `Reset order for "<name>"` (on Reset) |
| Sort Picker confirm (`mode`) | Any | `Sorted { mode, reversed: false }` | `Sorted by <mode.label()>` |
| `Action::ReverseOrder` | `GitHubOrder` | `GitHubOrderReversed` | `Order: GitHub Order (reversed)` |
| `Action::ReverseOrder` | `GitHubOrderReversed` | `GitHubOrder` | `Order: GitHub Order` |
| `Action::ReverseOrder` | `Sorted { mode, reversed }` | `Sorted { mode, reversed: !reversed }` | `Sorted by <next.label()>` |
| `Action::ReverseOrder` | `Custom { reversed }` | `Custom { reversed: !reversed }` | `Order: <next.label()>` |
| Manual move (`MoveRepoUp`/`Down`) | Any | `Custom { reversed: false }` | (unchanged) |

## Application State (`src/app/state.rs`)

### `AppState` (extended)
- `pub list_orders: HashMap<String, ListOrderState>`: Per-list active order state. Absent entry means `ListOrderState::GitHubOrder`.
- `pub fn active_list_order_state(&self) -> ListOrderState`: Returns the `ListOrderState` for the active user Star List (or `ListOrderState::GitHubOrder` for virtual views).

### `Toast` (normalized)
- `Toast::info`, `Toast::success`, `Toast::error` trim any accidental trailing single `.` (preserving `...` for in-progress messages if any) so no toast can regress into trailing-period inconsistency.

## Actions (`src/app/action.rs`)
- `Action::UndoOrder` renamed to `Action::ResetOrder`.

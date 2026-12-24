# Research: Status Bar Coordination & Spurious Feedback Fixes

## Decision 1: Hybrid Ownership Model for Persistent vs. Transient Indicators

- **Decision**: Keep all list-scoped persistent state indicators (`*unsaved`, sort badge, `[/filter]`, `[N selected]`) exclusively on the Repositories pane bottom-left border (`src/ui/repos_pane.rs`), and restrict the top status bar (`src/ui/header.rs`) to transient feedback (toasts, action pulses, idle `READY`) plus global sync/error status (`SyncStatus::Syncing`, `SyncStatus::Error`).
- **Rationale**: The top status bar is continuously overwritten by sync progress, toasts, and action pulses. Rendering list-scoped persistent pills in its idle fallback caused both visual duplication (appearing simultaneously with the pane border) and flickering whenever transient feedback appeared.
- **Alternatives considered**:
  - *Option A (Strictly transient top bar)*: Nearly identical, but less explicit about keeping global `SyncStatus::Error` visible in the top bar.
  - *Option B (Top bar owns mode pills)*: Rejected because transient messages would hide persistent state such as `*unsaved` during active work.

## Decision 2: Complete Audit of Spurious Action Pulses

All 8 `trigger_pulse` call sites in `src/app/update.rs` were audited:

| Action | Current Behavior | Root Cause of Spurious Pulse | Fix |
|--------|------------------|------------------------------|-----|
| `MoveRepoUp` / `MoveRepoDown` | Unconditionally calls `trigger_pulse("MOVED", 10)` | `move_selected_repo` returns `()` on early exit (wrong pane, active filter, non-user list, boundary) | Return `bool` from `move_selected_repo`; pulse only on `true` |
| `ReverseOrder` | Unconditionally calls `trigger_pulse("REORDERED", 10)` | `reverse_active_list_order` returns `()` when non-user list or `< 2` repos | Return `bool` from `reverse_active_list_order`; pulse only on `true` |
| `ResetOrder` | Unconditionally calls `trigger_pulse("RESET", 10)` | `reset_active_list_order` returns `()` when non-user list or already synced | Return `bool` from `reset_active_list_order`; pulse only on `true` |
| `FilterConfirm` | Unconditionally calls `trigger_pulse("FILTERED", 10)` | Pulses even when `filter_query.trim().is_empty()` | Pulse only when `!state.filter_query.trim().is_empty()` |
| `ClearFilter` | Unconditionally calls `trigger_pulse("FILTER CLEARED", 10)` | Pulses even when `filter_query` was already empty | Pulse only when `!state.filter_query.is_empty()` prior to clearing |
| `OpenSortPicker` | Calls `trigger_pulse("SORT", 10)` on modal open | Fires before user selects or confirms a sort | Move pulse to `modal_update.rs` on sort confirmation |
| `OpenThemePicker` | Calls `trigger_pulse("THEME", 10)` on modal open | Fires before user confirms a theme change | Move pulse to `modal_update.rs` on theme confirmation when theme changed |

- **Decision**: Guard every pulse on an actual state mutation so no-op and out-of-context keystrokes across all panes produce zero misleading feedback.
- **Rationale**: In TEA (`update()`), state-mutation helpers returning `bool` is idiomatic, zero-overhead, and 100% unit-testable.

## Decision 3: 3-Tier Status Message Casing Formula

An audit of `src/ui/header.rs`, `src/ui/repos_pane.rs`, `src/app/state.rs`, `src/app/update.rs`, `src/app/modal_update.rs`, and `src/domain/sort.rs` revealed three distinct message roles whose casing should follow an explicit, principled formula:

| Tier | Scope | Casing Rule | Examples | Rationale |
|------|-------|-------------|----------|-----------|
| 1 | Top-bar short status tags & action pulses (1–2 words, no punctuation) | **ALL CAPS** | `PUSH ACTIVE`, `AUTHENTICATING`, `SIGN IN`, `SYNC ACTIVE`, `MOVED`, `REORDERED`, `RESET`, `SORT`, `THEME`, `FILTERED`, `FILTER CLEARED` | Fixed-vocabulary telemetry/action tags act like instrument-panel LEDs; ALL CAPS maximizes peripheral scannability and separates them from prose toasts. |
| 2 | Top-bar descriptive toasts, spinner progress & errors | **Sentence case** (no trailing `.`, `...` for active progress, proper nouns preserved) | `Saving...`, `Syncing...`, `Created list "Rust"`, `Sorted by Name (A -> Z)`, `Error: <msg>` | Multi-word messages with dynamic names, paths, or error text are far more readable in Sentence case; `normalize_status_message` enforces punctuation hygiene. |
| 3 | Pane-border persistent metadata badges | **Title Case** + spaced ASCII arrows (` -> `) | `Stars ↓`, `Name A -> Z`, `Lang Z -> A`, `Custom`, `*Unsaved`, `[3 Selected]`, `[/query]` | Consistent Title Case eliminates arbitrary lowercase mixing (`*unsaved`, `[1 selected]`); spaced ` -> ` aligns compact badges with `SortMode::label()` (`Name (A -> Z)`) and avoids cramped `A→Z`. User filter text in `[/query]` remains verbatim. |

- **Decision**: Codify and document this 3-tier casing formula in `src/ui/header.rs` and verify every message site conforms during implementation.
- **Alternatives considered**:
  - *All Sentence case everywhere*: Reduces visual contrast between instant action pulses (`MOVED`) and prose toasts (`Reset order for "Rust"`).
  - *All UPPERCASE everywhere*: Makes multi-word toasts, repo/list names, and error messages hard to read.

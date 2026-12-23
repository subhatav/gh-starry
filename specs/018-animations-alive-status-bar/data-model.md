# Data Model & State Entities: Lively TUI Animations, Alive Status Bar, Unified Modals & Quit Confirmation

## 1. `AnimationState` (in `src/app/state.rs`)

Pure, lightweight animation state owned by `AppState`:

| Field | Type | Description |
|-------|------|-------------|
| `tick` | `u64` | Monotonic wrapping frame counter incremented on every `Action::Tick` (never blocked by modals) |
| `action_pulse_ticks` | `u8` | Remaining active-cadence ticks for transient user action feedback (e.g., 8–12 ticks on sort, filter, theme switch, stage reorder); decremented on `Action::Tick` |
| `active_action_label` | `Option<&'static str>` | Optional short static label for the live state pill during an action pulse (zero heap allocation) |

**Derived Pure Methods on `AppState`**:
- `pub fn is_animation_active(&self) -> bool`: Returns `true` when `sync_status` is loading/syncing, `PushInProgress` is open, `AccountAuth { validating: true, .. }`, or `animation.action_pulse_ticks > 0`.
- `pub fn has_active_operation(&self) -> bool`: Returns `true` when syncing or pushing.

## 2. `ModalState::ConfirmQuit` (in `src/app/state.rs`)

Extended variant to reflect both unsaved/staged changes and active background operations:

| Field | Type | Description |
|-------|------|-------------|
| `dirty_count` | `usize` | Number of lists with staged, unpushed reorder changes |
| `active_sync` | `bool` | Whether a background sync is currently in progress |
| `active_push` | `bool` | Whether a list push is currently in progress |

## 3. `Action::ForceQuit` (in `src/app/action.rs`)

- New action variant representing immediate panic-exit (`Ctrl+C` anywhere, or second `q` while `ModalState::ConfirmQuit` is open).
- Pure transition in `update()`: unconditionally sets `state.should_quit = true` and returns empty effects so the main loop exits cleanly and `TerminalGuard` restores the terminal.

## 4. `ModalKeyHint` & `KeyHintKind` (in `src/ui/modal/mod.rs`)

Shared footer specification for all modals:

| Type / Variant | Meaning | Semantic Style |
|----------------|---------|----------------|
| `KeyHintKind::Primary` | Primary confirm action (e.g., `[Enter]`, `[y]`) | Theme accent/primary bold |
| `KeyHintKind::Destructive` | Destructive confirm action (e.g., `[Enter]` Delete / `[q]` Force Quit) | Theme error/danger bold |
| `KeyHintKind::Cancel` | Dismiss / cancel action (e.g., `[Esc]`, `[n]`) | Theme muted/secondary bold |
| `KeyHintKind::Navigation` | Movement / scrolling / toggling (e.g., `[j/k]`, `[Tab]`, `[Space]`) | Theme info/secondary |

**Footer Layout Contract**:
1. Prepends a subtle horizontal divider (`─`) spanning `inner_width` in `palette.border_unfocused()`.
2. Renders each hint as `[Key] Label` with uniform spacing.
3. Keeps all hints on 1 line when total display width `<= inner_width`; otherwise wraps cleanly into balanced multi-line rows without splitting a `[Key] Label` pair across lines.

# Research & Design Decisions: Lively TUI Animations, Alive Status Bar, Unified Modals & Quit Confirmation

## 1. Adaptive Tick Cadence & Non-Blocking Modal Loop

- **Decision**: Compute `tick_rate` dynamically in `src/main.rs` from pure `state.is_animation_active()` — returning `80ms` when syncing, pushing, validating auth, or an action pulse is active, and `200ms` when idle. Poll `crossterm::event::poll` with `tick_rate.saturating_sub(last_tick.elapsed()).min(Duration::from_millis(50))` so keystrokes remain instant while idle wakeups drop to 5 Hz. Ensure `Action::Tick` in `src/app/update.rs` always advances animation counters and spinner ticks regardless of `state.modal`.
- **Rationale**: Eliminates wasted CPU wakeups at idle (5 FPS) while giving crisp 12.5 FPS motion during active operations and user feedback, and guarantees opening any modal never freezes background spinners or status bar animations.
- **Alternatives considered**: Fixed 100ms (10 FPS) loop (higher idle wakeup rate); separate animation thread (unnecessary complexity and violates single-threaded pure TEA).

## 2. Alive Top Status Bar Visual Composition

- **Decision**: Redesign `src/ui/header.rs` into a 3-zone bar using `&'static [&'static str]` frame tables (zero per-frame string allocations for glyphs):
  - **Left**: Shimmering star motif (``/``/`⋆`/`·`) styled with `ThemePalette::animation_accent` + `gh-starry` + optional `@username`.
  - **Center**: Live state pill (braille spinner during sync/save, compact `● PUSH ACTIVE` pill when `PushInProgress` modal is open, semantic badge + brief action pulse on user actions) or a calm idle `● Ready` indicator whose dot softly breathes between `animation_accent` and `muted`.
  - **Right**: Responsively abbreviated GitHub API rate-limit indicator.
- **Rationale**: Makes the top status bar continuously alive and informative while degrading gracefully on narrow terminals (`< 80` cols) and adapting to all 4 dark/light themes via `ThemePalette::animation_accent`.
- **Alternatives considered**: Full-bar animated rainbow/gradient (too noisy, hurts readability in light themes).

## 3. Shared Modal Chrome & Adaptive Keycap Footer

- **Decision**: Centralize modal rendering helpers in `src/ui/modal/mod.rs`:
  - `ModalKeyHint { key: &'static str, label: &'static str, kind: KeyHintKind }` where `KeyHintKind` is `Primary`, `Destructive`, `Cancel`, or `Navigation`.
  - `render_modal_footer(hints, inner_width, palette) -> Vec<Line<'static>>` that prepends a subtle `─` divider line, renders bracketed keycaps (`[Enter]`, `[Esc]`, etc.) with semantic theme styles, and stays on a single line when total width fits `inner_width` or wraps cleanly into balanced multi-line rows when narrow.
  - Migrate all 12 modal variants (`AccountAuth`, `ListForm`, `ConfirmDeleteList`, `ConfirmPush`, `ConfirmQuit`, `SortPicker`, `ThemePicker`, `PushInProgress`, `ListDetail`, `RepoDetail`, `Help`, `ManageLists`, `Export`) to use the shared chrome and footer helper.
- **Rationale**: Eliminates visual drift across modals, guarantees uniform `[Enter]`/`[Esc]` colors and hierarchy, and keeps modal height calculations exact.
- **Alternatives considered**: Hardcoding two-line footers on every modal (wastes vertical space on short confirmation dialogs).

## 4. Quit Confirmation & Panic-Exit Escape Hatch

- **Decision**:
  - `Action::Quit` checks `state.has_dirty_lists() || state.has_active_operation()` (syncing or pushing). If neither is true, sets `state.should_quit = true` immediately.
  - Otherwise opens `ModalState::ConfirmQuit { dirty_count, active_operation }`.
  - In `src/input.rs`, `Ctrl+C` ALWAYS maps to `Action::ForceQuit` (even when any modal is open, including `ConfirmQuit` and `PushInProgress`). While `ModalState::ConfirmQuit` is open, pressing `q` a second time ALSO maps to `Action::ForceQuit` (panic-exit), while `Enter`/`y` confirm and `Esc`/`n` cancel.
- **Rationale**: Protects users from accidentally losing staged reorders or interrupting active operations while guaranteeing two muscle-memory panic exits (double-`q` or `Ctrl+C`) that never trap the user.
- **Alternatives considered**: Always showing quit confirmation on every `q` press (adds friction when no work is at risk).

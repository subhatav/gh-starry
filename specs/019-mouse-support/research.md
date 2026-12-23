# Research: First-Class Mouse Support with Keyboard-First Ergonomics

**Feature**: `019-mouse-support`  
**Date**: 2026-12-23

## Decision 1: Terminal Mouse Capture Lifecycle
- **Decision**: Enable `crossterm::event::EnableMouseCapture` in `TerminalGuard::enter()` and disable via `crossterm::event::DisableMouseCapture` in both `TerminalGuard::drop()` and `install_panic_hook()`.
- **Rationale**: `gh-starry` already uses `TerminalGuard` + `install_panic_hook()` for `EnterAlternateScreen` / `LeaveAlternateScreen` and raw mode. Pairing `EnableMouseCapture` / `DisableMouseCapture` in the exact same RAII guard and panic hook guarantees 100% clean terminal restoration on normal exit, error return, or panic (FR-001, SC-004).
- **Alternatives considered**:
  - Runtime toggleable mouse capture (`m` keybinding): rejected during `clarify` (Q3 Option A: always-on capture + Help tip for `Shift`/`Option`+drag).

## Decision 2: Pure Hit-Testing Geometry (`LayoutHitMap`)
- **Decision**: Introduce a pure, deterministic `LayoutHitMap` struct (e.g., in `src/ui/layout.rs` or `src/ui/hit_map.rs`) computed from `(Rect, &AppState)` using the exact same layout math as `ui::render()`, and reuse it in both `ui::render()` and mouse hit-testing (`input::map_mouse_to_action()`).
- **Rationale**: Computing hit regions purely from `(terminal_rect, state)` keeps hit-testing 100% deterministic, side-effect-free, and unit-testable without a TTY or mutable render-time global state (Constitution III, FR-009). It also guarantees zero drift on terminal resize (`Event::Resize`) or compact layouts.
- **Alternatives considered**:
  - Mutating `AppState` during `ui::render()` to cache `Rect`s: violates `ui::render(frame, &AppState)` read-only immutability and TEA purity.

## Decision 3: Mouse-to-Action Mapping & TEA Purity
- **Decision**: Add `input::map_mouse_to_action(mouse: MouseEvent, area: Rect, state: &AppState) -> Option<Action>` alongside `input::map_key_to_action(key, state)`. Handle only `MouseEventKind::Down(MouseButton::Left)`, `MouseEventKind::ScrollUp`, and `MouseEventKind::ScrollDown`. Ignore `Moved`, `Drag`, `Up`, right/middle clicks, and double-click timing (FR-006).
- **Rationale**: Matches clarified strict-minimal scope (Click + Scroll only). New pure `Action` variants (e.g., `ClickListRow(usize)`, `ClickRepoRow(usize)`, `ScrollLists(i16)`, `ScrollRepos(i16)`, `ModalClickItem(usize)`, `ModalScroll(i16)`) or reuse of existing `Action` variants (`ModalCancel`, `ModalMoveUp`, `ModalMoveDown`, `FocusLists`, `FocusRepos`) flow through `app::update()`, ensuring 100% state consistency between mouse and keyboard (FR-004).
- **Alternatives considered**:
  - Mutating `AppState` directly in `src/main.rs` on mouse events: violates Constitution III (TEA).

## Decision 4: Modal Backdrop Dismissal Guardrails
- **Decision**: Classify every `ModalState` variant explicitly into:
  - **Backdrop-dismissible (non-blocking)**: `Help`, `RepoDetail`, `ListDetail`, `SortPicker`, `ThemePicker`, `ManageLists`, `ListForm`, `Export`, and non-onboarding/non-validating `AccountAuth`.
  - **Guarded (backdrop click ignored)**: `ConfirmDeleteList`, `ConfirmPush`, `PushInProgress`, `ConfirmQuit`, and `AccountAuth` when `is_onboarding || validating`.
- **Rationale**: Enforces FR-007 and FR-010 — prevents accidental dismissal of destructive confirmations, active push progress, or mandatory onboarding/auth validation while giving natural click-outside dismissal for browsing/picker/form modals.
- **Alternatives considered**:
  - Dismissing all modals on backdrop click: unsafe for `PushInProgress`, `ConfirmDeleteList`, `ConfirmPush`, `ConfirmQuit`, and onboarding `AccountAuth`.

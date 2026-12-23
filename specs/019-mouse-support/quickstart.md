# Quickstart Validation Guide: First-Class Mouse Support

**Feature**: `019-mouse-support`  
**Date**: 2026-12-23

## Automated Quality Gates (Non-Negotiable)
Run all four gates after implementation:
```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo machete
```

## Deterministic Unit Test Coverage
Verify without a TTY via `cargo nextest run`:
1. **Hit-map geometry**: `LayoutHitMap::compute(area, &state)` accurately maps wide and compact layouts, `< 60x16` guard, and active modal bounds.
2. **Workspace click & scroll**: Clicking Views/Lists/Repos rows updates focus and selection identically to keyboard navigation; wheel scroll over unfocused panes scrolls that pane and clamps cleanly on empty or short lists.
3. **Modal isolation & backdrop**: When any modal is open, clicks/scrolls never leak to workspace panes; clicking list items in `ManageLists` / `SortPicker` / `ThemePicker` selects/toggles; backdrop clicks dismiss non-blocking modals and are ignored on `ConfirmDeleteList`, `ConfirmPush`, `PushInProgress`, `ConfirmQuit`, and onboarding/validating `AccountAuth`.
4. **Strict-minimal gesture filtering**: `Moved`, `Drag`, `Up`, and non-left clicks return `None` (no-op).
5. **Keyboard interop**: Alternating mouse actions and keyboard actions produces identical `AppState` transitions.

## Manual TUI Smoke Check
1. Launch `cargo run` in a terminal (`>= 60x16`).
2. Click Star Lists, click repository rows, wheel-scroll both panes, then press `j`/`k` and `/` to confirm seamless keyboard continuation.
3. Open `?` (Help): verify mouse & `Shift`/`Option`+drag text-selection tip is documented, wheel-scroll the modal, and click outside to dismiss.
4. Open a destructive modal (e.g., `d` Delete List) and click outside: confirm it stays open.
5. Quit (`q`): verify the shell prompt receives no stray mouse escape sequences when moving the mouse.

# Quickstart Validation Guide: Redesigned Help Modal and Responsive Bottom Keybinding Ribbon

**Feature**: `specs/013-help-modal-responsive-ribbon/spec.md`

## Automated Validation

Run all four mandatory quality gates from the repository root:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo machete
```

## Targeted Unit Test Verification

1. **Help Modal Alignment & Wording (`src/ui/modal.rs`)**:
   - Verify all shortcut rows start their description at the exact same display column (`2 + max_key_width + 2`).
   - Verify no keybinding collides with its description across both macOS and non-macOS reorder labels.
   - Verify the Help modal title does not contain `"gh-starry"`.
   - Verify the Help modal text contains `"sidebar"` and does not contain `"left sidebar"`.
   - Verify Help modal renders cleanly at compact (60×20), standard (80×24), and wide (140×40) sizes via `TestBackend`.

2. **Responsive Bottom Keybinding Ribbon (`src/ui/detail_pane.rs`)**:
   - Sweep widths `0..=200` across all 7 `RibbonContext` variants and assert:
     - `line.width() <= usize::from(width)` (zero overflow / zero mid-word clipping).
     - For `width >= 8`, the rendered text ends with `"[?] Help"`.
     - For `width < 8`, the rendered text is empty.
   - Verify narrow-width priority retention (e.g., `UnsavedOrder` retains `[p] Push` and `[z] Reset` before `[s] Sort` / `[v] Reverse`).
   - Verify wide-width rendering includes full context hints (e.g., `[q] Quit` / `[a] Account` on wide terminals).

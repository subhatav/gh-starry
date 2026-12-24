# Quickstart Validation Guide: Help Modal & README Alignment

## Automated Verification

Run all four mandatory quality gates from the repository root:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo machete
```

## Targeted Test Scenarios

1. **Section & Entry Parity**: Unit tests in `src/ui/modal/help.rs` and `src/ui/modal/mod.rs` verify:
   - All 5 canonical section titles (`Navigation`, `Mouse`, `Star Lists`, `Sort & Order`, `Utilities`) appear in order.
   - Case-insensitivity note is rendered.
   - Unicode arrows (`↑`/`↓`, `←`/`→`) and OS-aware reorder keys (`Opt+↑/↓` / `Alt+↑/↓`) are rendered.
   - Compact single-row resize grouping (`[ / ] · { / } · |`) is present.
2. **Adaptive Layout & Scrolling**:
   - Wide viewport (e.g., `130×24` or `140×24`): Help modal renders in two-column layout and fits without scrolling (`max_scroll == 0`).
   - Narrow/compact viewport (e.g., `80×20` and `80×24`): Help modal falls back to single-column layout, renders without panics or truncation of key columns, and scrolls cleanly with scroll clamping.
3. **Hit-Map Consistency**:
   - `LayoutHitMap::compute` with `ModalState::Help` matches the rendered modal rect at both narrow (`80×24`) and wide (`140×24`) viewports.

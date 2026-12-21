# Quickstart Validation Guide: UI Alignment Fixes, Resize Clamping, Sync Loader Deduplication, and Redesigned Repo Detail Modal

## Automated Quality Gates (Constitution Principle V)

Run all four mandatory gates from the repository root:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo machete
```

## Unit & Headless Render Verification

- **Split-pane clamping**: Verify `ResizeSidebarGrow` repeated 10x followed by 1x `ResizeSidebarShrink` immediately reduces `compute_sidebar_width(terminal_width, sidebar_width_pct)` across terminal widths `80`, `120`, `160`, and `240` (and symmetrically for shrink -> grow).
- **Sidebar alignment**: Render `lists_pane::render` into `TestBackend` with focus on Views, Lists, and Repos; assert item text starts at the exact same column in all three focus states.
- **Sync loader deduplication**:
  - Render `header::render` + `repos_pane::render` with `SyncStatus::Loading` and `has_synced_once = false`: assert header has no sync text/spinner and repos pane shows centered loader.
  - Render with `SyncStatus::Loading` and `has_synced_once = true`: assert header shows spinner/progress and repos pane renders the repo table.
- **Bottom detail bar truncation**: Render `detail_pane::render` with a 200-char description and Unicode/emoji characters; assert single-line `...` truncation with no vertical overflow.
- **Repo Detail modal**:
  - Render `ModalState::RepoDetail` with stars, language, topics, Star List memberships, and a long description; assert badges, wrapped text, scroll indicator, and footer hints (`+/-/0`).
  - Dispatch `ResizeModalGrow`, `ResizeModalShrink`, `ResizeModalReset` and verify proportional size clamping and session persistence across close/reopen.

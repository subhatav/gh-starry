# Quickstart Validation Guide: Startup Sync Progress & Dynamic Pane Pagination

**Feature**: `007-startup-sync-progress-pagination`

## Prerequisites

- Rust toolchain installed (`cargo`, `rustfmt`, `clippy`, `cargo-nextest`, `cargo-machete`)
- Valid GitHub token via `GITHUB_TOKEN`, `GH_TOKEN`, or `gh auth token` (for live manual smoke test)

## Automated Verification (Mandatory Quality Gates)

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo machete
```

### Expected Automated Test Coverage

- **Pagination math (`src/domain/pagination.rs`)**:
  - `0` items -> zeroed `PaginationInfo`, `format_page_indicator` returns `None`.
  - Single-page (`8` items, `25` rows) -> `1-8 of 8`.
  - Multi-page (`92` items, `25` rows) -> Page 1 (`1-25 of 92`), Page 2 (`26-50 of 92`), Page 4 (`76-92 of 92`).
  - `visible_rows == 0` -> safely clamps `page_size` to `1` without panic.
  - Narrow width abbreviation (`Page 1/4 · 1-25 of 92` -> `P1/4`).
- **State transitions (`src/app/update.rs`)**:
  - `Action::Tick` advances `spinner_frame` only when loading.
  - `Action::SyncProgress` updates live counts; `Action::SyncSucceeded` sets `has_synced_once = true` and clears `sync_progress`.
  - `Action::PageDown` / `Action::PageUp` advance/retreat by `repos_page_size` or `lists_page_size` and clamp cleanly at bounds.
  - `Action::ViewportResized` updates page sizes dynamically.
- **TUI rendering (`TestBackend`)**:
  - Header renders animated spinner + live progress counts during initial sync and manual refresh.
  - Repos pane renders dedicated loading state on initial sync (`!has_synced_once`), and keeps existing repos visible during manual refresh (`has_synced_once`).
  - Lists pane and Repos pane borders render accurate `Page X/Y · A-B of N` indicators and recalculate across terminal resizes (`60x16`, `80x24`, `140x40`).

## Manual Smoke Test

1. Run `cargo run`.
2. Verify the TUI renders immediately with an animated spinner and live sync progress counts before repositories finish loading.
3. Press `r` to trigger a manual refresh; verify existing lists/repos stay visible while the header animates the spinner and live counts.
4. Press `PgDn` and `PgUp` in both the Lists pane and Repos pane; verify full-page jumps and accurate border indicators.
5. Resize the terminal window vertically and horizontally; verify page counts and visible item ranges update immediately without losing selection.
6. Press `?` and verify `PgUp` / `PgDn` are documented in the Help modal.

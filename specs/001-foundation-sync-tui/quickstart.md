# Quickstart Validation: Foundation, GitHub GraphQL Sync, and 2-Pane TUI Shell

**Feature**: `001-foundation-sync-tui` | **Date**: 2026-12-20

## Prerequisites

- Rust toolchain (`rustc`, `cargo`, `rustfmt`, `clippy`)
- `cargo-nextest` and `cargo-machete` installed
- GitHub authentication via `GITHUB_TOKEN`, `GH_TOKEN`, or an authenticated `gh` CLI (`gh auth status`)

## 1. Run Mandatory Quality Gates (Offline, No Terminal Required)

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo machete
```

**Expected**: All four commands exit `0` with zero warnings and zero unused dependencies.

## 2. Launch the Read-Only 2-Pane TUI

```sh
cargo run
```

**Expected**:
- Resolves token from `GITHUB_TOKEN` → `GH_TOKEN` → `gh auth token`.
- Displays loading indicator, then populates `All Stars`, `Uncategorized`, and all user Star Lists
  in the left pane, repositories in the right pane, and description/list memberships/rate limit in
  the bottom bar.
- `j`/`k` and `↑`/`↓` navigate cleanly; `Tab`/`h`/`l` switch focus between panes; `r` triggers a
  non-blocking refresh; `q` or `Ctrl+C` exits cleanly with terminal restored.

## 3. Run the Verification Spike (Manual, Against a Dedicated Test List)

Create a disposable test Star List on GitHub.com (e.g., `gh-starry-spike`) with at least 3 starred
repositories, then run:

```sh
GH_STARRY_SPIKE_LIST="gh-starry-spike" cargo nextest run --test order_spike -- --ignored --nocapture
```

**Expected**:
- Logs observed display order (LIFO vs FIFO) and minimum reliable pacing delay across candidate
  intervals.
- Record the empirical results in `specs/001-foundation-sync-tui/order-spike-findings.md`.

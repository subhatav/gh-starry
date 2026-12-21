# Implementation Plan: Foundation, GitHub GraphQL Sync, and 2-Pane TUI Shell

**Branch**: `001-foundation-sync-tui` | **Date**: 2026-12-20 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/001-foundation-sync-tui/spec.md`

## Summary

Initialize `gh-starry` as a lean, panic-free Rust TUI following the Elm architecture (TEA),
implementing GitHub authentication resolution (`GITHUB_TOKEN` / `GH_TOKEN` / `gh auth token`), a
paginated async GraphQL v4 client over `reqwest` (`rustls-tls`) for Star Lists, starred
repositories, and rate limits, a read-only 2-pane `ratatui` TUI with Vim navigation and live
refresh (`r`), and an `#[ignore]` verification spike to empirically confirm GitHub.com's Star List
ordering and pacing granularity before Phase 3.

## Technical Context

**Language/Version**: Rust (Edition 2021, stable toolchain)

**Primary Dependencies**: `ratatui`, `crossterm`, `tokio` (minimal features), `reqwest`
(`rustls-tls`, `json`, `default-features = false`), `serde`, `serde_json`, `thiserror`, `anyhow`

**Storage**: None (GitHub.com is the single source of truth; zero local database or disk cache)

**Testing**: `cargo nextest run` (pure unit tests for domain/app state + `#[ignore]` live
verification spike)

**Target Platform**: macOS & Linux terminal emulators (ANSI + UTF-8)

**Project Type**: Single standalone Rust binary (`gh-starry`, `gh` CLI extension compatible)

**Performance Goals**: Responsive 60fps TUI event loop; non-blocking async GraphQL sync

**Constraints**: Zero `unwrap_used`/`expect_used` in non-test code; `clippy::pedantic` with
`-D warnings`; pure-Rust TLS (no OpenSSL); zero CLI subcommands; no tokens written to disk

**Scale/Scope**: Accounts with 0 to 10,000+ starred repositories across arbitrary Star Lists via
full Relay cursor pagination

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Idiomatic, Panic-Free Rust**: PASS — `[lints.clippy]` enforces `pedantic = "warn"`,
  `unwrap_used = "deny"`, `expect_used = "deny"`; `thiserror` for internal errors, `anyhow` at
  `main.rs` boundary.
- **II. Lean Footprint & Single Source of Truth**: PASS — minimal crate list, no SQLite, no CLI
  subcommands, no token persistence to disk.
- **III. Elm-Style Testable Architecture (TEA)**: PASS — `src/domain/` and `src/app/` are 100% pure
  and unit-tested without TTY or network; `src/github/` and `src/ui/` are isolated at the edges.
- **IV. Safe, Transparent GitHub Mutations**: PASS — Feature 001 TUI is strictly read-only; the
  only mutation is in the manual `#[ignore]` verification spike targeting a user-specified test
  list and strictly preserving other lists.
- **V. Mandatory Quality Gates**: PASS — every phase and task closes with `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete`.

*Post-Design Re-Check*: All 5 principles remain satisfied with zero violations.

## Project Structure

### Documentation (this feature)

```text
specs/001-foundation-sync-tui/
├── plan.md                   # This file
├── research.md               # Phase 0 research decisions
├── data-model.md             # Domain models, AppState, Action, Effect
├── quickstart.md             # Validation & verification spike guide
├── contracts/
│   └── graphql-queries.md    # GitHub GraphQL v4 queries & spike mutation
├── checklists/
│   └── requirements.md       # Spec quality checklist
└── tasks.md                  # Phase 2 output (/speckit-tasks)
```

### Source Code (repository root)

```text
Cargo.toml
src/
├── main.rs            # Entry point, tokio runtime, terminal RAII guard, event loop
├── lib.rs             # Library root exposing modules for unit/integration tests
├── domain/
│   ├── mod.rs
│   └── models.rs      # StarList, Repository, RateLimit, SyncSnapshot
├── app/
│   ├── mod.rs
│   ├── state.rs       # AppState, PaneFocus, SidebarEntry, SyncStatus
│   ├── action.rs      # Action & Effect enums
│   └── update.rs      # Pure update(&mut AppState, Action) -> Vec<Effect> + unit tests
├── github/
│   ├── mod.rs
│   ├── auth.rs        # Token resolution (GITHUB_TOKEN -> GH_TOKEN -> gh auth token)
│   ├── queries.rs     # GraphQL query/mutation strings & serde DTOs
│   └── client.rs      # Async reqwest GraphQL client + cursor pagination
└── ui/
    ├── mod.rs         # Root 2-pane + detail/status bar layout composer
    ├── lists_pane.rs  # Left sidebar: All Stars, Uncategorized, Star Lists + counts
    ├── repos_pane.rs  # Right pane: Repositories table for active list
    ├── detail_pane.rs # Bottom bar: description, memberships, rate limit, key hints
    └── theme.rs       # Clean, accessible color palette

tests/
└── order_spike.rs     # #[ignore] live verification spike for LIFO/FIFO & pacing delay
```

**Structure Decision**: Single Rust package with `src/lib.rs` + `src/main.rs` matching `IDEA.md`'s
Elm-style module layout so unit tests and `tests/order_spike.rs` can import `gh_starry::*` cleanly.

## Complexity Tracking

No constitution violations; table not required.

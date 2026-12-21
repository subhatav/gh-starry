# Research: Foundation, GitHub GraphQL Sync, and 2-Pane TUI Shell

**Feature**: `001-foundation-sync-tui` | **Date**: 2026-12-20

## 1. GitHub GraphQL API v4 for User Star Lists

- **Decision**: Use GitHub GraphQL API v4 (`https://api.github.com/graphql`) with hand-written,
  strongly-typed `serde` request/response structs over `reqwest` (`rustls-tls`, `json`).
- **Rationale**:
  - GitHub's REST API does not expose User Star Lists; GraphQL v4 is the only supported interface
    (`viewer.lists`, `viewer.starredRepositories`, `rateLimit`, and `updateUserListsForItem`).
  - Hand-written `serde` structs avoid heavy GraphQL codegen macro crates (`cynic`, `graphql_client`),
    keeping compile times fast and the dependency tree minimal (Constitution Principle II).
  - `reqwest` with `rustls-tls` provides pure-Rust TLS (no OpenSSL system dependency) and
    automatically honors `HTTP_PROXY` / `HTTPS_PROXY` environment variables.
- **Alternatives considered**:
  - `octocrab`: Adds significant transitive dependencies and wraps REST primarily; GraphQL still
    requires raw queries.
  - `graphql_client`: Adds proc-macro build overhead and schema snapshot maintenance.

## 2. Pagination Strategy for Star Lists & Starred Repositories

- **Decision**: Fetch `viewer.lists` (with nested `items` pagination per list) and
  `viewer.starredRepositories` (paginated at 100 nodes per page) sequentially with cursor-based
  Relay pagination (`pageInfo { hasNextPage endCursor }`), capturing `rateLimit` on every response.
- **Rationale**:
  - Accounts with >100 starred repositories or >100 items in a Star List require cursor pagination to
    guarantee 100% completeness (FR-003).
  - Extracting `list_ids` per repository by cross-referencing `viewer.lists` items with
    `viewer.starredRepositories` accurately derives `Uncategorized` (repos with empty `list_ids`)
    and preserves GitHub's exact list item order for each Star List.
- **Alternatives considered**:
  - Single-page fetch (`first: 100`): Truncates data for active GitHub users.

## 3. Authentication Resolution Precedence

- **Decision**: Resolve token in strict order:
  1. `GITHUB_TOKEN` environment variable (non-empty, trimmed).
  2. `GH_TOKEN` environment variable (non-empty, trimmed).
  3. Subprocess fallback: `gh auth token` (stdout trimmed, non-empty).
  Never persist tokens to disk or log token values in errors.
- **Rationale**: Matches `gh` CLI conventions, supports zero-config usage when `gh` is logged in,
  and satisfies Constitution Principle II.
- **Alternatives considered**:
  - Interactive token prompt / config file: Violates Constitution Principle II (no tokens written to
    disk).

## 4. Elm-Style (TEA) Async Runtime & Terminal Lifecycle

- **Decision**: Use `tokio` (minimal features: `rt`, `macros`, `sync`, `time`) with a main event
  loop that combines `crossterm` key/resize events and `tokio::sync::mpsc` async effect results into
  a single `Action` enum, passed to a pure `update(&mut AppState, Action) -> Vec<Effect>` function.
  Terminal setup/teardown uses a RAII guard (`Drop`) plus a panic hook to guarantee raw mode and
  alternate screen are always restored.
- **Rationale**:
  - Keeps 100% of state transitions (`AppState`, navigation, sidebar filtering, sync state) pure and
    unit-testable without a TTY or network (Constitution Principle III).
  - Non-blocking `tokio::spawn` for `Effect::FetchAll` keeps the TUI responsive at 60fps during
    initial load and live refresh (`r`).
- **Alternatives considered**:
  - Synchronous blocking `reqwest::blocking`: Freezes the TUI during network calls and blocks `q`
    or resize events.

## 5. Verification Spike for Star List Ordering & Pacing

- **Decision**: Implement the verification spike as an `#[ignore]` integration test
  (`tests/order_spike.rs`) gated by `GH_STARRY_SPIKE_LIST` (the name of a dedicated test Star List)
  plus a findings template/record in `specs/001-foundation-sync-tui/order-spike-findings.md`.
- **Rationale**:
  - Keeping it `#[ignore]` ensures `cargo nextest run` never touches live GitHub state during normal
    CI or local test runs.
  - Using the project's own `github::client` and `updateUserListsForItem` mutation validates the
    exact code path Phase 3 will use, testing candidate delays (e.g., 100ms, 500ms, 1000ms) and
    confirming LIFO vs FIFO display order on GitHub.com.
- **Alternatives considered**:
  - Standalone `curl` shell script: Duplicates auth/GraphQL logic and doesn't exercise the Rust
    client.

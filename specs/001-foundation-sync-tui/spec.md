# Feature Specification: Foundation, GitHub GraphQL Sync, and 2-Pane TUI Shell

**Feature Branch**: `001-foundation-sync-tui`

**Created**: 2026-12-20

**Status**: Draft

**Input**: User description: "Feature 001: Foundation, GitHub GraphQL Sync, and 2-Pane TUI Shell — Cargo project setup with strict [lints.clippy] and lean [profile.release], GitHub auth resolution (GITHUB_TOKEN / GH_TOKEN / gh auth token fallback), async GraphQL client (reqwest with rustls-tls) to fetch all Star Lists + all Starred Repos (paginated) + rate limit status, verification spike to confirm exact GitHub.com Star List display order (LIFO vs FIFO) and minimum pacing delay for deterministic reordering, and read-only 2-pane ratatui TUI (Lists pane + Repos pane + detail/status bar) with vim navigation and live refresh (r)."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Authenticate and Sync Live GitHub Star Lists (Priority: P1)

As a GitHub user with starred repositories and Star Lists, I want `gh-starry` to automatically
resolve my GitHub credentials and fetch all of my Star Lists, all of my starred repositories
(across all pages), and my current API rate-limit status directly from GitHub.com so that I
immediately see an accurate, live view of my stars without manual setup or a local database.

**Why this priority**: Without live authentication and complete paginated syncing from GitHub.com,
no other TUI or list-management capability can function.

**Independent Test**: Can be fully tested by launching the application with a valid GitHub token
(or an authenticated `gh` CLI session) and verifying that all Star Lists, all starred repositories
beyond a single page, the computed Uncategorized count, and the remaining API rate limit match
GitHub.com.

**Acceptance Scenarios**:

1. **Given** a valid token is set in `GITHUB_TOKEN` or `GH_TOKEN`, **When** the user launches
   `gh-starry`, **Then** the application resolves the token without writing it to disk, fetches all
   Star Lists and all paginated starred repositories, and displays the live rate-limit budget.
2. **Given** neither `GITHUB_TOKEN` nor `GH_TOKEN` is set, **When** `gh` CLI is installed and
   authenticated, **Then** the application falls back to `gh auth token` and completes the sync.
3. **Given** no valid credentials are available (no env var and `gh auth token` fails or is missing),
   **When** the user launches `gh-starry`, **Then** the application exits gracefully with a clear,
   actionable authentication error message and never panics.
4. **Given** a user has more than 100 starred repositories or multiple Star Lists, **When** the
   initial sync runs, **Then** pagination fetches every repository and every list membership
   without truncation.

---

### User Story 2 - Browse and Navigate in a Read-Only 2-Pane TUI (Priority: P1)

As a keyboard-first developer, I want a responsive 2-pane terminal interface (Lists sidebar on the
left, Repositories table on the right, and a detail/status bar at the bottom) with Vim-style
navigation and live refresh so that I can inspect my Star Lists, Uncategorized stars, and
repository metadata effortlessly.

**Why this priority**: The 2-pane TUI is the primary user interface and foundation for all future
list organization, sorting, and export features.

**Independent Test**: Can be fully tested by navigating between `All Stars`, `Uncategorized`, and
individual Star Lists, moving focus between panes, scrolling through repositories, inspecting the
detail bar, triggering a live refresh (`r`), and quitting cleanly (`q`).

**Acceptance Scenarios**:

1. **Given** sync has completed, **When** the TUI renders, **Then** the left pane displays
   `All Stars`, `Uncategorized`, a separator, and all user Star Lists with accurate repository
   counts; the right pane displays repositories for the currently selected list; and the bottom bar
   displays the selected repository's description, list memberships, and remaining rate limit.
2. **Given** the user is in either pane, **When** they press `j`/`k` or `↓`/`↑`, **Then** the
   selection moves smoothly within bounds, and switching lists in the left pane immediately updates
   the right pane and resets its selection safely.
3. **Given** the user is in the Lists pane, **When** they press `Tab` or `l`, **Then** focus moves
   to the Repos pane; pressing `Tab` or `h` returns focus to the Lists pane.
4. **Given** the TUI is running, **When** the user presses `r`, **Then** a non-blocking live refresh
   re-fetches Star Lists, starred repositories, and rate limit from GitHub.com while keeping the UI
   responsive and indicating loading state.
5. **Given** the TUI is running, **When** the user presses `q` (or `Ctrl+C`), **Then** the terminal
   state is cleanly restored (raw mode disabled, alternate screen exited) and the process exits
   with status 0.

---

### User Story 3 - Verify GitHub.com Star List Ordering & Pacing Behavior (Priority: P2)

As the maintainer of `gh-starry`, I want an explicit, repeatable verification spike against a real
test Star List to confirm GitHub.com's exact display order (LIFO vs FIFO) and minimum pacing delay
between sequential list-membership updates so that Phase 3's minimal-diff reordering design is
grounded in verified behavior rather than assumptions.

**Why this priority**: Reordering Star Lists on GitHub.com is a core differentiator of `gh-starry`,
and its algorithm depends on empirically verified timestamp granularity and display order.

**Independent Test**: Can be tested independently by running the documented verification procedure
against a dedicated test Star List and recording the observed display order and minimum reliable
delay in a findings document.

**Acceptance Scenarios**:

1. **Given** a dedicated test Star List with at least 3 repositories, **When** repositories are
   removed and re-added sequentially with measured delays, **Then** the exact display order on
   GitHub.com (LIFO vs FIFO) is confirmed and documented.
2. **Given** sequential list-membership updates are tested at candidate delays (e.g., 100ms, 500ms,
   1000ms), **When** the resulting order is inspected via GraphQL and GitHub.com web UI, **Then**
   the minimum reliable pacing delay for deterministic ordering is documented for Phase 3.

---

### User Story 4 - Lean Project Foundation & Architectural Separation (Priority: P2)

As a contributor, I want the project initialized with strict compiler/lint enforcement, lean release
settings, and an Elm-style separation between pure state transitions and I/O effects so that every
future feature builds on a panic-free, 100% unit-testable foundation.

**Why this priority**: Establishing the Elm-style architecture and non-negotiable quality gates in
Feature 001 prevents architectural drift in Phases 2–4.

**Independent Test**: Can be verified by running the four mandatory quality gates (`cargo fmt --check`,
`cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) and confirming
that pure state-transition unit tests run without a terminal or network connection.

**Acceptance Scenarios**:

1. **Given** the initialized repository, **When** all four quality gates are executed, **Then** all
   pass with zero warnings, zero unused dependencies, and zero panics in non-test code.
2. **Given** the pure state transition module (`update(state, action) -> (state, effects)`),
   **When** unit tests simulate navigation, list selection, sync completion, and error actions,
   **Then** all state transitions are verified deterministically without a TTY or network.

---

### Edge Cases

- **Empty account / zero stars**: User has 0 starred repositories and 0 Star Lists — TUI renders
  empty states cleanly without index-out-of-bounds errors.
- **No Star Lists**: User has starred repositories but 0 Star Lists — `All Stars` and
  `Uncategorized` show equal counts and all starred repositories remain browsable.
- **Network or proxy failure**: Request times out, returns HTTP 401/403/5xx, or hits a GraphQL
  error — TUI surfaces a clear non-fatal error message in the status bar (or exits cleanly if
  initial auth fails) without panicking or corrupting terminal state.
- **Rate limit exhausted**: Remaining rate limit is 0 — status bar clearly highlights the
  exhausted state and reset time.
- **Terminal resize**: User resizes the terminal window to small dimensions — layout degrades
  gracefully without panicking or truncating critical focus indicators.
- **Repository with missing metadata**: Repository has `null` description or `null` primary
  language — displays clean fallback text (e.g., empty/dash) without panicking.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST initialize as a standalone `gh-starry` package with strict lint
  configuration (`clippy::pedantic`, denied `unwrap_used` and `expect_used` in non-test code) and a
  lean release profile.
- **FR-002**: System MUST resolve GitHub authentication in strict precedence order: `GITHUB_TOKEN`,
  then `GH_TOKEN`, then `gh auth token` CLI fallback, and MUST NEVER write tokens to disk.
- **FR-003**: System MUST fetch all user Star Lists, all starred repositories (with full cursor
  pagination), list-to-repository memberships, and current GraphQL rate-limit status directly from
  GitHub.com without any local database.
- **FR-004**: System MUST compute virtual views for `All Stars` (all starred repositories) and
  `Uncategorized` (starred repositories belonging to zero Star Lists) alongside all user Star Lists.
- **FR-005**: System MUST render a read-only 2-pane TUI consisting of:
  - Left pane: Star Lists sidebar (`All Stars`, `Uncategorized`, separator, user Star Lists with
    item counts).
  - Right pane: Repositories list for the active sidebar entry (name with owner, star count,
    primary language, last updated indicator).
  - Bottom bar: Selected repository description, list memberships, rate-limit status, and concise
    keybinding hints.
- **FR-006**: System MUST support keyboard navigation: `j`/`k` and `↓`/`↑` for vertical movement,
  `Tab`/`h`/`l` for switching focus between Lists and Repos panes, `r` for non-blocking live
  refresh, and `q`/`Ctrl+C` for clean exit with terminal restoration.
- **FR-007**: System MUST follow an Elm-style architecture (`State -> Action -> pure update() ->
  view()`) where all navigation, selection, view filtering, and sync-state transitions are pure
  functions covered by unit tests that require neither a terminal nor network access.
- **FR-008**: System MUST perform non-blocking asynchronous network I/O so the TUI remains responsive
  during initial load and live refresh (`r`), displaying a visible loading indicator while syncing.
- **FR-009**: System MUST respect standard proxy environment variables (`HTTP_PROXY`/`HTTPS_PROXY`)
  and use pure-Rust TLS with no OpenSSL system dependency.
- **FR-010**: Feature 001 MUST include a repeatable verification spike (script or ignored integration
  test + documented findings) confirming GitHub.com's exact Star List display order (LIFO vs FIFO)
  and minimum reliable pacing delay between sequential `updateUserListsForItem` calls.

### Key Entities

- **StarList**: A user-defined GitHub Star List with unique node ID, name, optional description,
  and ordered list of repository IDs belonging to it.
- **Repository**: A starred GitHub repository with unique node ID, `nameWithOwner`, optional
  description, stargazer count, optional primary language, `updatedAt` timestamp, `starredAt`
  timestamp, URL, and the set of Star List IDs it belongs to.
- **RateLimit**: Current GitHub GraphQL API quota state (`remaining`, `limit`, `resetAt`).
- **SidebarEntry**: A selectable item in the Lists pane — either `AllStars`, `Uncategorized`, or a
  specific `StarList`.
- **AppState**: The complete in-memory TUI state (loaded lists, repositories, active pane focus,
  selected list index, selected repo index, loading status, error/status message, rate limit).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Users with an existing `GITHUB_TOKEN`, `GH_TOKEN`, or authenticated `gh` CLI can
  launch `gh-starry` and view their live Star Lists and repositories with zero additional
  configuration.
- **SC-002**: 100% of a user's Star Lists and paginated starred repositories (including accounts
  with >100 stars) are loaded accurately with zero local persistence files created.
- **SC-003**: All keyboard navigation actions (`j`/`k`, `↓`/`↑`, `Tab`/`h`/`l`, `r`, `q`) respond
  immediately without blocking the UI thread, and terminal state is restored cleanly on every exit
  path.
- **SC-004**: 100% of pure state-transition and domain logic is covered by deterministic unit tests
  that execute without a terminal or network connection.
- **SC-005**: All four mandatory quality gates (`cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) pass with zero
  errors and zero warnings.
- **SC-006**: The Star List ordering verification spike produces a documented, empirically verified
  conclusion on display order (LIFO vs FIFO) and minimum pacing delay for Phase 3.

## Assumptions

- Users have a GitHub.com account with GraphQL API v4 access (personal access token with `read:user`
  / `user` scope or an authenticated `gh` CLI session).
- Feature 001 is strictly read-only in the TUI; list CRUD (`n`/`R`/`D`), list assignment (`m`),
  sorting/reordering (`s`/`S`/`J`/`K`/`P`), fuzzy search (`/`), and export (`e`) are out of scope
  and deferred to Phases 2–4.
- The verification spike is executed manually against a user-designated test Star List (never
  automatically against production lists during `cargo nextest run`).
- Standard terminal emulators supporting ANSI escape sequences and UTF-8 are targeted.

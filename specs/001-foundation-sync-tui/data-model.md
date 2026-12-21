# Data Model: Foundation, GitHub GraphQL Sync, and 2-Pane TUI Shell

**Feature**: `001-foundation-sync-tui` | **Date**: 2026-12-20

## Domain Entities (`src/domain/models.rs`)

### `StarList`
- `id: String` — GitHub GraphQL node ID (unique, non-empty).
- `name: String` — Display name of the Star List.
- `description: Option<String>` — Optional list description.
- `repo_ids: Vec<String>` — Ordered list of repository node IDs in the exact order returned by
  GitHub GraphQL.

### `Repository`
- `id: String` — GitHub GraphQL node ID (unique, non-empty).
- `name_with_owner: String` — Canonical `owner/repo` identifier.
- `description: Option<String>` — Optional repository description.
- `stargazer_count: u64` — Current star count.
- `primary_language: Option<String>` — Primary programming language name, if any.
- `updated_at: String` — ISO-8601 timestamp of last repository update.
- `starred_at: String` — ISO-8601 timestamp of when the user starred the repository.
- `url: String` — Repository HTML URL.
- `list_ids: Vec<String>` — IDs of all `StarList`s containing this repository (empty if
  uncategorized).

### `RateLimit`
- `remaining: u32` — Remaining GraphQL points in the current window.
- `limit: u32` — Maximum GraphQL points per window.
- `reset_at: String` — ISO-8601 timestamp when the quota resets.

### `SyncSnapshot`
- `lists: Vec<StarList>` — All user Star Lists.
- `repos: Vec<Repository>` — All starred repositories (keyed/indexed for O(1) lookup or stored in
  `HashMap<String, Repository>` alongside ordered `all_repo_ids: Vec<String>`).
- `rate_limit: RateLimit` — Latest observed GraphQL rate limit.

## Application State (`src/app/state.rs`)

### `PaneFocus`
- `Lists` — Left sidebar focused (default on startup).
- `Repos` — Right repository table focused.

### `SidebarEntry`
- `AllStars` — Virtual view of all starred repositories.
- `Uncategorized` — Virtual view of repositories where `repo.list_ids.is_empty()`.
- `List(usize)` — Index into `AppState::lists`.

### `SyncStatus`
- `Idle` — No active network request.
- `Loading` — Initial sync or live refresh in flight.
- `Error(String)` — Last sync failed; retains previously loaded data if any.

### `AppState`
- `lists: Vec<StarList>`
- `repos: Vec<Repository>` (ordered as returned by `viewer.starredRepositories`)
- `rate_limit: Option<RateLimit>`
- `focus: PaneFocus`
- `selected_sidebar: usize` — Bounded to `0..sidebar_entries().len()`.
- `selected_repo: usize` — Bounded to `0..visible_repos().len().max(1)`.
- `sync_status: SyncStatus`
- `should_quit: bool`

## Pure State Transitions (`src/app/action.rs` & `src/app/update.rs`)

### `Action`
- `MoveDown` (`j` / `↓`)
- `MoveUp` (`k` / `↑`)
- `FocusLists` (`h`)
- `FocusRepos` (`l`)
- `ToggleFocus` (`Tab`)
- `Refresh` (`r`)
- `SyncSucceeded(SyncSnapshot)`
- `SyncFailed(String)`
- `Quit` (`q` / `Ctrl+C`)

### `Effect`
- `FetchAll` — Instructs the async runtime to fetch all Star Lists, starred repos, and rate limit
  from GitHub.com and emit `Action::SyncSucceeded` or `Action::SyncFailed`.

### Invariants
1. `selected_sidebar` is always `< sidebar_entries().len()` (minimum 2 entries: `AllStars`,
   `Uncategorized`).
2. Changing `selected_sidebar` resets `selected_repo` to `0`.
3. `MoveDown` / `MoveUp` clamp to valid bounds and never underflow or panic on empty lists.
4. `Refresh` when `sync_status == SyncStatus::Loading` is a no-op (prevents duplicate concurrent
   syncs).

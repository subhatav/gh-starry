# Tasks: Foundation, GitHub GraphQL Sync, and 2-Pane TUI Shell

**Input**: Design documents from `specs/001-foundation-sync-tui/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/graphql-queries.md`, `quickstart.md`

**Tests**: Unit tests for pure domain & Elm-style state transitions are required by Constitution
Principle III and FR-007. Live verification spike is an `#[ignore]` integration test (FR-010).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Maps to User Stories in `spec.md` (`[US1]`, `[US2]`, `[US3]`, `[US4]`)
- Exact file paths included in every task

---

## Phase 1: Setup (Project Initialization — US4 Foundation)

**Purpose**: Initialize the standalone `gh-starry` Cargo package with strict lints, lean release
profile, and module skeleton.

- [ ] T001 Create `Cargo.toml` for `gh-starry` with minimal dependencies (`ratatui`, `crossterm`, `tokio` minimal features, `reqwest` with `default-features = false` + `rustls-tls` + `json`, `serde`, `serde_json`, `thiserror`, `anyhow`), `[lints.clippy]` (`pedantic = "warn"`, `unwrap_used = "deny"`, `expect_used = "deny"`), and lean `[profile.release]` (`lto = true`, `codegen-units = 1`, `strip = true`) in `Cargo.toml`
- [ ] T002 [P] Create library root and module declarations (`domain`, `app`, `github`, `ui`) in `src/lib.rs`
- [ ] T003 [P] Create `.gitignore` covering `/target`, Cargo artifacts, and editor swap files in `.gitignore`

---

## Phase 2: Foundational (Pure Domain Models & Elm-Style State Core)

**Purpose**: Establish pure domain entities and Elm-style (`State -> Action -> pure update()`) core
that all user stories depend on.

** CRITICAL**: Must complete before User Story phases begin.

- [ ] T004 [P] Define pure domain structs `StarList` (`StarList.id`, `StarList.name`, `StarList.description`, `StarList.repo_ids`), `Repository` (`Repository.id`, `Repository.name_with_owner`, `Repository.description`, `Repository.stargazer_count`, `Repository.primary_language`, `Repository.updated_at`, `Repository.starred_at`, `Repository.url`, `Repository.list_ids`), `RateLimit` (`RateLimit.remaining`, `RateLimit.limit`, `RateLimit.reset_at`), and `SyncSnapshot` per `specs/001-foundation-sync-tui/data-model.md` in `src/domain/models.rs` and `src/domain/mod.rs`
- [ ] T005 [P] Define `Action` and `Effect` enums per `specs/001-foundation-sync-tui/data-model.md` in `src/app/action.rs`
- [ ] T006 Define `PaneFocus`, `SidebarEntry`, `SyncStatus`, and `AppState` (`AppState.selected_sidebar`, `AppState.selected_repo`, `AppState.sync_status`, `AppState.should_quit`) with pure helper methods `sidebar_entries()`, `visible_repos()`, `selected_repository()`, and list counts per `specs/001-foundation-sync-tui/data-model.md` in `src/app/state.rs`
- [ ] T007 Implement pure `update(&mut AppState, Action) -> Vec<Effect>` enforcing all state invariants (bounds clamping, sidebar-change repo-index reset, no duplicate concurrent refresh while `SyncStatus::Loading`) in `src/app/update.rs` and `src/app/mod.rs`
- [ ] T008 Add comprehensive unit tests for `AppState` and `update()` covering empty accounts, `AllStars`/`Uncategorized`/user-list filtering, vertical bounds clamping, pane focus switching, `Refresh` deduplication, `SyncSucceeded`, `SyncFailed`, and `Quit` (zero TTY/network required) in `src/app/update.rs`

**Checkpoint**: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete` pass on pure domain & app core.

---

## Phase 3: User Story 1 — Authenticate and Sync Live GitHub Star Lists (Priority: P1)  MVP

**Goal**: Resolve GitHub credentials without writing tokens to disk and fetch all Star Lists,
all paginated starred repositories, memberships, and rate-limit status from GitHub.com.

**Independent Test**: Unit tests verify auth precedence (`GITHUB_TOKEN` → `GH_TOKEN` → `gh auth token`)
and GraphQL response parsing/membership mapping; live launch syncs all lists and >100 starred repos.

- [ ] T009 [P] [US1] Implement typed `AuthError` (`thiserror`) and token resolution (`GITHUB_TOKEN` → `GH_TOKEN` → `gh auth token` subprocess fallback) without ever logging or persisting tokens, plus unit tests for env precedence and missing-token errors, in `src/github/auth.rs`
- [ ] T010 [P] [US1] Define GraphQL query/mutation constants (`FetchUserLists`, `FetchListItems`, `FetchStarredRepos`, `UpdateUserListsForItem`) and `serde` response DTOs per `specs/001-foundation-sync-tui/contracts/graphql-queries.md`, plus unit tests for deserialization (including `null` description/language), in `src/github/queries.rs`
- [ ] T011 [US1] Implement typed `GitHubError` (`thiserror`) and async `GitHubClient` over `reqwest` (`rustls-tls`, `json`, auto proxy env) with Relay cursor pagination for `viewer.lists`, per-list `items`, and `viewer.starredRepositories`, cross-referencing `Repository.list_ids` and capturing `RateLimit`, in `src/github/client.rs` and `src/github/mod.rs`
- [ ] T012 [US1] Add unit tests for `GitHubClient` membership cross-referencing (`All Stars` vs `Uncategorized` vs multi-list repos) and GraphQL error handling in `src/github/client.rs`

**Checkpoint**: Auth resolution and full paginated GraphQL sync are complete and unit-tested.

---

## Phase 4: User Story 2 — Browse and Navigate in a Read-Only 2-Pane TUI (Priority: P1)

**Goal**: Render a responsive 2-pane `ratatui` TUI (Lists sidebar, Repos table, detail/status bar)
with Vim navigation (`j`/`k`/`↑`/`↓`/`Tab`/`h`/`l`), non-blocking live refresh (`r`), and clean
exit (`q`/`Ctrl+C`).

**Independent Test**: Launch `cargo run`, navigate lists and repos, switch focus, trigger live
refresh (`r`), resize terminal, and quit cleanly (`q`) with terminal restored.

- [ ] T013 [P] [US2] Define accessible color palette and highlight styles (focused vs unfocused pane borders, selection highlight, rate-limit warning) in `src/ui/theme.rs`
- [ ] T014 [P] [US2] Implement left sidebar renderer (`All Stars`, `Uncategorized`, separator, user Star Lists with counts) in `src/ui/lists_pane.rs`
- [ ] T015 [P] [US2] Implement right pane repository list renderer (`nameWithOwner`, formatted star count, primary language fallback, updated indicator, empty-state message) in `src/ui/repos_pane.rs`
- [ ] T016 [P] [US2] Implement bottom detail & status bar renderer (selected repo description, list memberships, `RateLimit` remaining/limit with exhausted warning, loading/error status, keybinding hints) in `src/ui/detail_pane.rs`
- [ ] T017 [US2] Compose root 2-pane + detail/status bar layout in `src/ui/mod.rs`
- [ ] T018 [US2] Implement `src/main.rs` with `tokio` async runtime, RAII terminal guard (`Drop` + panic hook restoring raw mode and alternate screen), `crossterm` key/resize event mapping to `Action`, non-blocking `tokio::spawn` execution of `Effect::FetchAll`, initial auth resolution, and clean exit (`q` / `Ctrl+C`) in `src/main.rs`

**Checkpoint**: Full read-only 2-pane TUI is functional end-to-end with non-blocking live refresh.

---

## Phase 5: User Story 3 — Verify GitHub.com Star List Ordering & Pacing Behavior (Priority: P2)

**Goal**: Provide a repeatable, manual verification spike against a user-designated test Star List
to confirm LIFO vs FIFO display order and minimum pacing delay for Phase 3.

**Independent Test**: `GH_STARRY_SPIKE_LIST="<test-list>" cargo nextest run --test order_spike -- --ignored --nocapture` runs safely against only the named test list, preserves all other lists, and outputs observed ordering and pacing results.

- [ ] T019 [US3] Add `update_user_lists_for_item` helper method on `GitHubClient` (strictly taking full preserved list IDs) in `src/github/client.rs`
- [ ] T020 [US3] Create `#[ignore]` integration test gated by `GH_STARRY_SPIKE_LIST` that removes and re-adds 3 test repos sequentially across candidate delays (e.g., 100ms, 500ms, 1000ms), strictly preserving all other Star Lists, and prints observed GraphQL order in `tests/order_spike.rs`
- [ ] T021 [P] [US3] Create findings template document for recording empirical LIFO/FIFO and pacing delay results in `specs/001-foundation-sync-tui/order-spike-findings.md`

**Checkpoint**: Verification spike is ready for manual execution against a test Star List without affecting normal `cargo nextest run`.

---

## Phase 6: Polish & Mandatory Quality Gates

**Purpose**: Verify all four non-negotiable Constitution Principle V quality gates across the entire
codebase.

- [ ] T022 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete` and fix any formatting, pedantic lint, test, or unused-dependency issues across `Cargo.toml`, `src/`, and `tests/`

---

## Dependencies & Execution Order

- **Phase 1 (Setup)** → **Phase 2 (Foundational)**: Sequential; Phase 2 blocks all user stories.
- **Phase 3 (US1 — Auth & GraphQL)** and **Phase 4 (US2 — UI panes T013–T017)**: Can run in parallel
  after Phase 2; `src/main.rs` (T018) integrates both US1 and US2.
- **Phase 5 (US3 — Verification Spike)**: Depends on Phase 3 (`GitHubClient`).
- **Phase 6 (Polish & Quality Gates)**: Runs after all desired phases complete.

## Parallel Execution Examples

- **Phase 2**: T004 (`src/domain/models.rs`) and T005 (`src/app/action.rs`) in parallel.
- **Phase 3**: T009 (`src/github/auth.rs`) and T010 (`src/github/queries.rs`) in parallel.
- **Phase 4**: T013 (`theme.rs`), T014 (`lists_pane.rs`), T015 (`repos_pane.rs`), and T016
  (`detail_pane.rs`) all in parallel.

## Implementation Strategy

- **MVP First**: Complete Phases 1–4 for a fully working, panic-free, read-only 2-pane `gh-starry`
  TUI synced live with GitHub.com.
- **Empirical De-Risking**: Complete Phase 5 before starting Phase 3 of `IDEA.md` (sorting &
  pushing order).
- **Gate Discipline**: Never mark any phase complete until all four commands in T022 pass cleanly.

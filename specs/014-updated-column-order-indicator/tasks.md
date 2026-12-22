# Tasks: Updated Column Date Accuracy & Repo Re-ordering Indicator UX

**Input**: Design documents from `specs/014-updated-column-order-indicator/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `quickstart.md`

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: User story label (`[US1]`, `[US2]`, `[US3]`)

---

## Phase 1: User Story 1 - Accurate Repository Last-Updated Date (Priority: P1)  MVP

**Goal**: Source each repository's displayed and sorted `Updated` timestamp from GitHub's `pushedAt` field (with `updatedAt` fallback when `pushedAt` is null or empty).

**Independent Test**: Deserialize mocked GraphQL responses with both `pushedAt: Some(...)` and `pushedAt: None` and verify `Repository.updated_at` matches `pushedAt` when present and falls back to `updatedAt` when absent.

- [X] T001 [P] [US1] Add `pushedAt` to `FETCH_STARRED_REPOS_QUERY` and add `pushed_at: Option<String>` to `RepositoryNodeDto` (per `data-model.md` `RepositoryNodeDto.pushed_at` and `RepositoryNodeDto.updated_at`) in `src/github/queries.rs`
- [X] T002 [US1] Map `pushed_at` (with non-empty fallback to `updated_at`) into `Repository.updated_at` (per `data-model.md` `Repository.updated_at`) in `src/github/client.rs`
- [X] T003 [US1] Add unit tests verifying `pushedAt` preference and `updatedAt` fallback when `pushedAt` is null or empty in `src/github/client.rs`

**Checkpoint**: `Updated` column, `SortMode::Updated`, Repo Details modal, and exports all reflect `pushedAt` with `updatedAt` fallback.

---

## Phase 2: User Story 2 - Self-Correcting Custom Order State on Manual Reorder (Priority: P1)

**Goal**: Automatically revert `list_orders` to `ListOrderState::GitHubOrder` whenever manual reordering (or reversing) restores the exact synced GitHub order.

**Independent Test**: Move a repo down one slot (`MoveRepoDown` → dirty + `Custom`), then move it back up (`MoveRepoUp` → clean + `GitHubOrder` without pressing `z`).

- [X] T004 [P] [US2] Update `move_selected_repo` to remove `&list.id` from `state.list_orders` when `!state.is_list_dirty(&list.id)` after `set_staged_order`, and ensure `reverse_active_list_order` similarly clears `list_orders` if reversing restores the synced order in `src/app/update.rs`
- [X] T005 [US2] Add unit tests for moving repoA below repoB and back above repoB (asserting `!is_list_dirty` and `active_list_order_state() == ListOrderState::GitHubOrder`) and for `z` reset in `src/app/update.rs`

**Checkpoint**: Manual reordering never leaves a stale `Custom` label when the list matches the synced GitHub order.

---

## Phase 3: User Story 3 - Clean Repos Pane Chrome & Bottom-Left Status Badges (Priority: P2)

**Goal**: Keep the Repos pane top border strictly for list name, count, and pagination; render compact non-default order badges (hidden in `GitHubOrder`), filter badges, and selection counts on the bottom-left border.

**Independent Test**: Render `repos_pane::render` with `TestBackend` across default `GitHubOrder`, sorted, unsaved `Custom`, filtered, and multi-selected states and verify exact top and bottom border contents.

- [X] T006 [P] [US3] Implement `ListOrderState::compact_badge(self) -> Option<&'static str>` (returning `None` for `GitHubOrder` and compact badges for all non-default states) plus unit tests in `src/domain/sort.rs`
- [X] T007 [US3] Update `render` in `src/ui/repos_pane.rs` so the top border shows strictly list name, count, and right-aligned pagination, and the bottom-left border (`title_bottom`) shows active compact order badge (with `*unsaved` when dirty), filter badge, and selection count
- [X] T008 [US3] Update and add Ratatui `TestBackend` rendering tests covering default clean borders, non-default sort/unsaved order badges, filter badge, and selection count on the bottom-left border in `src/ui/repos_pane.rs`

**Checkpoint**: All three user stories are complete and independently verified.

---

## Phase 4: Polish & Constitutional Quality Gates

**Purpose**: Verify formatting, lints, full test suite, and dependency hygiene across the entire workspace.

- [X] T009 Run all four mandatory quality gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) and fix any issues in the workspace

---

## Dependencies & Execution Order

- **US1 (T001 → T002 → T003)**, **US2 (T004 → T005)**, and **US3 (T006 → T007 → T008)** touch disjoint files (`src/github/*`, `src/app/update.rs`, `src/domain/sort.rs` + `src/ui/repos_pane.rs`) and can be implemented in parallel or sequentially in priority order (US1 → US2 → US3).
- **T009** runs after all implementation and test tasks complete.

## Implementation Strategy

- **MVP First**: Complete Phase 1 (US1) and Phase 2 (US2) first to fix both user-visible bugs immediately.
- **Incremental UX Polish**: Complete Phase 3 (US3) to streamline the Repos pane borders, then run Phase 4 (T009) quality gates.

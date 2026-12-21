# Feature Specification: Sorting and Reordering Star Lists on GitHub.com

**Feature Branch**: `003-sort-reorder-push`

**Created**: 2026-12-20

**Status**: Draft

**Input**: User description: "Feature 003: Sorting and Reordering Star Lists on GitHub.com — Dynamic sort modes (s): Stars, Updated, Name, Language, Starred Date + Reverse (S); Manual reordering (J/K) staged in memory with dirty/unsaved indicator and Undo (u); Pure, heavily unit-tested Minimal-Diff Reorder Planner (computes minimum repos to move); Confirm Push (P) modal showing exact mutation count & rate limit remaining, followed by paced sequential updateUserListsForItem execution (strictly preserving all other lists each repo belongs to) with a live progress bar; Safe failure handling (stop on error, report progress, re-fetch list) and unsaved-order warning on quit (q)."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Stage Dynamic Sorting & Manual Reordering in Memory (Priority: P1)

As a GitHub user curating a Star List, I want to dynamically sort repositories by Stars, Updated,
Name, Language, or Starred Date (`s`), reverse the current list order (`S`), and manually move
individual repositories down or up (`J`/`K`) in memory with zero API calls, a visible `*unsaved
order` indicator, and instant Undo (`u`) so that I can perfect my list order before pushing anything
to GitHub.com.

**Why this priority**: In-memory staging lets users experiment freely with zero latency and zero
rate-limit spend until they are satisfied with the exact order.

**Independent Test**: Can be fully tested in unit tests and the TUI by selecting a user Star List,
applying each sort mode (`s`), reversing (`S`), manually moving items (`J`/`K`), verifying the
dirty indicator (`*`) appears in both the sidebar and Repos pane header, and pressing `u` to discard
unstaged changes back to the last synced GitHub order.

**Acceptance Scenarios**:

1. **Given** a user Star List is active in the Repos pane, **When** the user presses `s`, **Then** a
   Sort Picker modal opens with options: Stars (desc), Updated (desc), Name (asc), Language (asc),
   and Starred Date (desc); selecting an option reorders the staged list in memory and marks the
   list dirty (`*unsaved order`).
2. **Given** a user Star List is active, **When** the user presses `S`, **Then** the current staged
   order is reversed in memory and the list is marked dirty (unless reversing restores the original
   GitHub order, in which case the dirty flag clears).
3. **Given** a user Star List is active and the Repos pane is focused, **When** the user presses
   `J` or `K`, **Then** the selected repository swaps down or up by one position, the selection
   cursor follows the moved repository, and the list is marked dirty.
4. **Given** a Star List has an unstaged local order, **When** the user presses `u`, **Then** the
   staged order is discarded, the list reverts to its last synced GitHub.com order, and a toast
   confirms the discard.
5. **Given** a virtual view (`All Stars` or `Uncategorized`) is active, **When** the user attempts
   to manually reorder (`J`/`K`) or push (`P`), **Then** no reorder or push is triggered and a
   clear toast explains that only user Star Lists can be reordered on GitHub.com.

---

### User Story 2 - Compute Minimal-Diff Reorder Plan (Priority: P1)

As a GitHub user with large Star Lists, I want `gh-starry` to compute the minimum number of
repositories that must be moved via remove/re-add mutations to reach my target order so that pushing
a reordered list uses the fewest possible GraphQL API calls and completes as fast as possible.

**Why this priority**: Minimizing API calls protects the user's GraphQL rate limit and keeps push
times short, especially on large Star Lists.

**Independent Test**: Can be 100% verified via deterministic unit tests in `src/domain/sort.rs`
without a terminal or network, covering already-sorted lists (0 moves), single-item swaps, full
reversals, and arbitrary permutations, verifying that simulating the planned moves on the current
order ALWAYS produces the exact target order.

**Acceptance Scenarios**:

1. **Given** a current GitHub order and an identical target order, **When** the minimal-diff planner
   runs, **Then** it produces 0 moves (0 API calls).
2. **Given** a current GitHub order `[A, B, C, D]` and target order `[A, C, D, B]` (under GitHub's
   empirically verified FIFO `UserList.items` append-to-end semantics), **When** the planner runs,
   **Then** it identifies the maximal already-ordered prefix subsequence `[A, C, D]` and plans only
   1 repo move (`B` = 2 API calls) instead of moving all 4 repos.
3. **Given** any permutation of a Star List, **When** the planned remove-and-re-add sequence is
   simulated on the current order, **Then** the resulting order equals the target order 100% of the
   time.

---

### User Story 3 - Confirm & Push Order to GitHub.com with Live Progress (Priority: P1)

As a GitHub user, I want to press `P` on a dirty Star List to preview the exact number of
repositories to move, total API calls (`2 * moves`), and my remaining rate limit in a Confirm Push
modal, and upon confirmation watch a live progress bar while `gh-starry` executes paced sequential
`updateUserListsForItem` mutations (strictly preserving every other Star List each repository
belongs to).

**Why this priority**: Pushing the staged order safely and transparently to GitHub.com is the
flagship feature of `gh-starry` (Constitution Principle IV).

**Independent Test**: Can be tested via unit tests for the Confirm Push modal, rate-limit warning,
progress updates, and completion reconciliation, plus live TUI testing against a test Star List.

**Acceptance Scenarios**:

1. **Given** a user Star List has an unstaged order, **When** the user presses `P`, **Then** a
   Confirm Push modal displays the list name, exact repos to move (`M`), total API calls (`2 * M`),
   and remaining rate limit (highlighting a warning if `2 * M >= remaining`).
2. **Given** the user confirms the Push modal (`Enter`), **When** sequential execution runs,
   **Then** a live progress bar updates after each repository completes (`k / M`), each repo is
   removed from the target list and re-added with a conservative pacing delay (default 250ms,
   empirically validated in Feature 001's spike) while strictly preserving all other Star Lists the
   repo belongs to.
3. **Given** all `M` moves succeed, **When** the push finishes, **Then** `gh-starry` performs a
   fast targeted re-fetch of only the mutated Star List (not a full 30–40s `fetch_all()`), clears
   the dirty indicator, and displays a success toast.

---

### User Story 4 - Safe Mid-Push Failure Recovery & Unsaved-Order Quit Guard (Priority: P2)

As a user pushing remote changes, I want `gh-starry` to halt immediately on any mid-push error,
report exactly how many repositories were moved before the failure, and re-fetch the mutated Star
List so the TUI never lies about GitHub.com state; and I want a quit confirmation modal if I press
`q` while any Star List has an unpushed local order.

**Why this priority**: Guarantees crash/error truthfulness and prevents accidental loss of staged
manual reorders (Constitution Principle IV).

**Independent Test**: Can be fully verified in unit tests simulating mid-push failure (confirming
targeted list re-fetch effect is emitted and error toast reports progress) and pressing `q` with
dirty vs clean lists.

**Acceptance Scenarios**:

1. **Given** a push fails partway through (e.g., on repo 3 of 7), **When** the error occurs,
   **Then** sequential execution stops immediately, an error toast reports `"Moved 2/7 repos before
   error: <reason>"`, and a targeted re-fetch of the mutated Star List runs so TUI state matches
   GitHub.com.
2. **Given** one or more Star Lists have an unpushed local order, **When** the user presses `q`,
   **Then** a Confirm Quit modal warns that unsaved order changes will be discarded; pressing
   `Enter`/`y` exits cleanly and pressing `Esc`/`n` cancels the quit.
3. **Given** no Star Lists have an unpushed local order, **When** the user presses `q`, **Then** the
   application exits immediately as before.

---

### Edge Cases

- **No-op push**: User stages a reorder and then manually moves items back to the original GitHub
  order — dirty flag clears automatically; pressing `P` on a clean list shows an info toast
  `"List order is already synced with GitHub.com."` and makes zero API calls.
- **Empty or single-item list**: Sorting, reversing, or moving `J`/`K` on a list with 0 or 1 repos
  is a safe no-op with zero panics.
- **Missing language/description during Language sort**: Repositories with `primary_language == None`
  sort deterministically at the end (after named languages) with `name_with_owner` as a stable
  secondary tie-breaker.
- **Mutating list memberships while dirty**: Opening `ManageLists` or deleting a list cleanly
  reconciles or clears any stale staged order for affected lists.
- **Push in flight**: While a push is running, global navigation/mutation keys are blocked until
  the push finishes or fails.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST implement pure sorting modes in `src/domain/sort.rs`: `Stars` (descending),
  `Updated` (descending), `Name` (ascending, case-insensitive), `Language` (ascending, `None` last,
  tie-broken by `Name`), and `StarredAt` (descending), plus `Reverse` (`S`) and manual swap
  (`J`/`K`).
- **FR-002**: System MUST stage all sort/reverse/manual-reorder changes per Star List in memory
  (`staged_orders: HashMap<String, Vec<String>>`) with zero API calls, automatically clearing the
  dirty entry when the staged order matches the synced GitHub order, and supporting Undo (`u`).
- **FR-003**: System MUST display a clear dirty indicator (`*`) next to modified Star Lists in the
  left sidebar and `*unsaved order` in the Repos pane title.
- **FR-004**: System MUST implement a pure, 100% unit-tested Minimal-Diff Reorder Planner
  (`plan_minimal_reorder(current: &[String], target: &[String]) -> ReorderPlan`) using GitHub's
  empirically verified FIFO `UserList.items` append-to-end semantics (longest already-ordered
  prefix subsequence stays untouched; remaining items are moved in forward target order).
- **FR-005**: System MUST open a Sort Picker modal (`s`) and a Confirm Push modal (`P`) showing
  list name, exact repos to move (`M`), total API calls (`2 * M`), and remaining rate limit (with
  warning if `2 * M >= remaining`).
- **FR-006**: System MUST execute confirmed pushes sequentially in `src/github/sync_order.rs` with
  a configurable pacing delay (default `250ms`, based on Feature 001's `100ms` empirical floor),
  strictly preserving all other Star Lists each repository belongs to on both remove and re-add
  `updateUserListsForItem` calls, and streaming live progress (`completed / total`) to the TUI.
- **FR-007**: System MUST render a live progress bar modal/overlay while a push is in flight.
- **FR-008**: On push completion or mid-push failure, System MUST halt immediately on error, report
  exact progress in a toast, and perform a fast targeted re-fetch of only the mutated Star List via
  `FETCH_LIST_ITEMS_QUERY` (`fetch_single_list_items`) so TUI state always matches GitHub.com.
- **FR-009**: System MUST prompt with a Confirm Quit modal when `q` is pressed while any Star List
  has an unpushed staged order.
- **FR-010**: All code MUST satisfy all four mandatory quality gates (`cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) with zero
  `unwrap_used`/`expect_used` in non-test code.

### Key Entities

- **SortMode**: `Stars`, `Updated`, `Name`, `Language`, `StarredAt`.
- **ReorderPlan**: `{ list_id: String, moves: Vec<String>, total_api_calls: usize }` — pure output
  of `plan_minimal_reorder`.
- **PushProgress**: `{ list_id: String, list_name: String, completed: usize, total: usize, current_repo: String }`.
- **ModalState Extensions**: `SortPicker { selected: usize }`, `ConfirmPush { list_id, list_name, moves, total_api_calls }`, `PushInProgress(PushProgress)`, `ConfirmQuit { dirty_count: usize }`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Users can sort by all 5 modes (`s`), reverse (`S`), manually reorder (`J`/`K`), and
  undo (`u`) in memory with zero API calls and clear dirty indicators.
- **SC-002**: `plan_minimal_reorder` is verified by deterministic unit tests (including simulation
  round-trip checks across edge cases and permutations) to produce the exact target order with
  minimal moves.
- **SC-003**: Confirmed pushes (`P`) preview exact mutation count & rate limit, preserve all other
  Star Lists on every moved repo, display a live progress bar, and re-sync only the mutated list.
- **SC-004**: Mid-push failures halt immediately, report exact moved count, and re-fetch the mutated
  list; quitting with unsaved orders prompts for confirmation.
- **SC-005**: All four mandatory quality gates pass with zero warnings and zero unused dependencies.

## Assumptions

- Feature 001's empirical verification spike (`specs/001-foundation-sync-tui/order-spike-findings.md`)
  confirmed that GitHub GraphQL `UserList.items` returns items in FIFO order (removing and re-adding
  moves an item to the end of `UserList.items`) and `100ms` pacing was 100% deterministic; `250ms`
  is used as the conservative default pacing delay.
- Fuzzy search (`/`), open in browser (`o`), and Markdown/JSON export (`e`) remain out of scope for
  Feature 003 and are deferred to Phase 4.

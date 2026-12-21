# Feature Specification: Star List CRUD and Multi-List Repo Organization

**Feature Branch**: `002-list-crud-organization`

**Created**: 2026-12-20

**Status**: Draft

**Input**: User description: "Feature 002: Star List CRUD and Multi-List Repo Organization — GraphQL mutations (createUserList, updateUserList, deleteUserList, updateUserListsForItem), Create (n), Rename (R), and Delete (D) Star Lists from the Lists pane with confirmation modal, Manage Lists modal (m) to assign/unassign a repo across single or multiple lists, Multi-select repos (Space) for batch list assignment, and clean error handling and status/toast notifications."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Create, Rename, and Delete Star Lists (Priority: P1)

As a GitHub user organizing my starred repositories, I want to create (`n`), rename (`R`), and
delete (`D`) Star Lists directly from the Lists pane in `gh-starry` so that I can maintain my
Star List taxonomy without leaving the terminal.

**Why this priority**: Managing the lifecycle of Star Lists is a prerequisite for organizing
repositories into meaningful categories.

**Independent Test**: Can be fully tested by focusing the Lists pane, creating a new Star List via
`n` (entering a name and optional description), renaming it via `R`, and deleting it via `D` after
confirming in the confirmation modal, verifying that the sidebar, counts, and GitHub.com state stay
in sync.

**Acceptance Scenarios**:

1. **Given** the Lists pane is focused, **When** the user presses `n`, **Then** a Create List modal
   opens with a text input for the list name; submitting a non-empty name creates the Star List on
   GitHub.com, updates the sidebar immediately on success, and displays a confirmation toast.
2. **Given** a user-created Star List is selected in the Lists pane, **When** the user presses `R`,
   **Then** a Rename List modal opens pre-filled with the current list name; submitting a new
   non-empty name renames the list on GitHub.com, updates the sidebar, and displays a confirmation
   toast.
3. **Given** a user-created Star List is selected in the Lists pane, **When** the user presses `D`,
   **Then** a Delete Confirmation modal opens naming the list and its repository count; confirming
   deletes the Star List on GitHub.com (without unstarring any repositories), removes it from the
   sidebar, clamps selection safely, and displays a confirmation toast.
4. **Given** `All Stars` or `Uncategorized` is selected in the Lists pane, **When** the user presses
   `R` or `D`, **Then** no destructive modal opens and a clear status/toast message explains that
   virtual views cannot be renamed or deleted.

---

### User Story 2 - Manage Single-Repo List Memberships (Priority: P1)

As a GitHub user, I want to press `m` on a selected repository to open a Manage Lists modal where I
can toggle membership across one or multiple Star Lists and save once so that I can categorize a
repository into multiple lists in seconds.

**Why this priority**: Assigning repositories across multiple Star Lists is the core organizational
workflow of `gh-starry`.

**Independent Test**: Can be fully tested by selecting a repository in the Repos pane, pressing `m`,
toggling two or more Star Lists with `Space`, confirming with `Enter`, and verifying that the
repository's memberships update on GitHub.com, in the detail bar, and in sidebar counts (including
`Uncategorized`).

**Acceptance Scenarios**:

1. **Given** a repository is selected in the Repos pane (with no multi-select active), **When** the
   user presses `m`, **Then** the Manage Lists modal opens showing every user Star List with
   checkboxes reflecting the repository's current memberships.
2. **Given** the Manage Lists modal is open, **When** the user navigates with `j`/`k`/`Up`/`Down`,
   toggles checkboxes with `Space`, and confirms with `Enter`, **Then** the application sends a
   single membership update to GitHub.com with the exact selected list set, updates in-memory state,
   and displays a confirmation toast.
3. **Given** the Manage Lists modal is open, **When** the user presses `Esc` (or `q`), **Then** the
   modal closes with zero API calls and no state changes.

---

### User Story 3 - Batch Multi-Select List Assignment (Priority: P2)

As a GitHub user with dozens of uncategorized stars, I want to toggle multi-select on multiple
repositories using `Space` in the Repos pane and then press `m` to apply Star List membership
changes to all selected repositories in a single batch so that I can organize large backlogs
rapidly.

**Why this priority**: Batch assignment eliminates repetitive single-repo workflows when triaging
many starred repositories.

**Independent Test**: Can be fully tested by selecting 3 repositories with `Space` in the Repos
pane, pressing `m`, toggling target Star Lists, confirming with `Enter`, and verifying that all 3
repositories are updated sequentially on GitHub.com while preserving untouched list memberships
unless explicitly changed, with a summary toast upon completion.

**Acceptance Scenarios**:

1. **Given** the Repos pane is focused, **When** the user presses `Space` on a repository, **Then**
   that repository's selection marker toggles on/off and the Repos pane title or footer shows the
   count of selected repositories.
2. **Given** two or more repositories are multi-selected, **When** the user presses `m`, **Then**
   the Manage Lists modal opens in batch mode showing tri-state checkbox indicators (all selected,
   some selected, none selected) for each Star List.
3. **Given** the Manage Lists modal is open in batch mode, **When** the user toggles a list and
   confirms with `Enter`, **Then** each selected repository is updated on GitHub.com with only the
   explicitly toggled lists added or removed (strictly preserving untouched lists on every repo),
   multi-select clears on success, and a summary toast reports the updated count.
4. **Given** the user has active multi-selections, **When** they press `Esc` in the Repos pane,
   **Then** all multi-selections are cleared without opening a modal or making API calls.

---

### User Story 4 - Clean Error Handling & Toast Notifications (Priority: P2)

As a user performing remote mutations on GitHub.com, I want clear, non-blocking status and toast
notifications for every mutation (in-progress, success, and partial or total failure) so that I
always know what succeeded, what failed, and never lose trust in the TUI state.

**Why this priority**: Remote mutations can fail due to network drops, validation errors (e.g.,
duplicate list name), or rate limits; transparent feedback is required by Constitution Principle IV.

**Independent Test**: Can be fully tested by simulating mutation failures (e.g., empty name
validation, GraphQL error, or mid-batch failure) in unit tests and verifying that error toasts
render cleanly, never panic, and accurately report partial batch progress.

**Acceptance Scenarios**:

1. **Given** any mutation succeeds, **When** the async result returns, **Then** a concise success
   toast appears in the footer/status area and automatically clears on the next user action or
   timeout.
2. **Given** a Create/Rename/Delete or Manage Lists mutation fails on GitHub.com, **When** the error
   returns, **Then** an error toast displays the actionable failure reason, in-memory state is not
   corrupted, and the TUI remains fully responsive.
3. **Given** a batch multi-select update fails partway through (e.g., on repo 2 of 4), **When** the
   failure occurs, **Then** batch execution stops immediately, applies the already-succeeded updates
   to in-memory state, and displays an error toast reporting how many repositories succeeded before
   the failure.

---

### Edge Cases

- **Empty list name**: Submitting an empty or whitespace-only name in Create or Rename modal is
  rejected inline with a validation message and makes zero API calls.
- **Zero Star Lists**: User presses `m` when they have 0 Star Lists — modal or toast informs them
  to create a Star List first with `n`.
- **Duplicate list name**: GitHub GraphQL rejects creating/renaming to an existing list name —
  error toast surfaces GitHub's GraphQL message cleanly without closing or corrupting state.
- **Switching lists while multi-select is active**: Switching sidebar entries clears or scopes
  multi-select cleanly so hidden repositories are never accidentally mutated.
- **Modal input isolation**: While any modal (Create, Rename, Delete Confirm, Manage Lists) is open,
  global keybindings (`q`, `r`, `n`, `R`, `D`, `m`) are captured by the modal and do not trigger
  background actions.
- **Concurrent mutation guard**: While a mutation is in flight, additional mutation triggers are
  ignored with a status indicator so remote state cannot race.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST implement GitHub GraphQL v4 mutations for `createUserList`,
  `updateUserList`, `deleteUserList`, and `updateUserListsForItem` using strongly-typed `serde`
  DTOs and `thiserror` error handling.
- **FR-002**: System MUST allow creating (`n`), renaming (`R`), and deleting (`D`) Star Lists from
  the Lists pane via dedicated modals, including an explicit confirmation modal before deletion.
- **FR-003**: System MUST block renaming or deleting virtual views (`All Stars`, `Uncategorized`)
  and inform the user via a status/toast notification.
- **FR-004**: System MUST allow opening the Manage Lists modal (`m`) for the currently selected
  repository to toggle membership across one or multiple Star Lists and apply changes on `Enter`
  (or cancel with zero API calls on `Esc`).
- **FR-005**: System MUST support toggling multi-select (`Space`) on repositories in the Repos pane,
  displaying visual selection markers and the selected count, and clearing selections with `Esc` or
  on sidebar change.
- **FR-006**: System MUST support batch list assignment when `m` is pressed with active
  multi-selections, using tri-state checkboxes (`All`, `Some`, `None`) so untouched `Some` lists
  are strictly preserved per repository while toggled lists are added or removed across all selected
  repositories.
- **FR-007**: System MUST execute batch `updateUserListsForItem` mutations sequentially, stopping
  immediately on mid-batch failure, applying already-succeeded updates to in-memory state, and
  reporting exact progress in an error toast.
- **FR-008**: System MUST display non-blocking status/toast notifications (info/success/error) for
  mutation lifecycle events and update in-memory `AppState` (lists, repo memberships, sidebar
  counts) immediately upon mutation success without requiring a full re-fetch of all starred repos.
- **FR-009**: All modal state transitions, input validation, tri-state batch planning, and
  post-mutation state reconciliation MUST be pure functions in `src/app/` covered by deterministic
  unit tests requiring neither a terminal nor network access.
- **FR-010**: All code MUST satisfy all four mandatory quality gates (`cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) with zero
  `unwrap_used`/`expect_used` in non-test code.

### Key Entities

- **ModalState**: Active modal overlay in `AppState` — `None`, `CreateList`, `RenameList`,
  `ConfirmDeleteList`, or `ManageLists`.
- **TriState**: Batch checkbox state for a Star List in `ManageLists` — `Checked` (all selected
  repos belong), `Indeterminate` (some belong; untouched on save), or `Unchecked` (none belong).
- **Toast**: Transient notification with `ToastKind` (`Info`, `Success`, `Error`) and `message`.
- **BatchMembershipPlan**: Purely computed list of `(repo_id, final_list_ids)` pairs derived from
  selected repositories and `ManageLists` toggle changes.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Users can create, rename, and delete Star Lists end-to-end inside the TUI with
  immediate sidebar and count updates and zero local database files.
- **SC-002**: Users can assign a single repository to multiple Star Lists or batch-assign multiple
  selected repositories in one modal workflow while preserving all untouched list memberships.
- **SC-003**: Every mutation error or mid-batch failure halts safely, preserves accurate in-memory
  state, and surfaces an actionable toast message with zero panics.
- **SC-004**: 100% of modal transitions, tri-state batch computation, and state reconciliation
  logic is covered by deterministic unit tests runnable without a terminal or network.
- **SC-005**: All four mandatory quality gates (`cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) pass with zero
  warnings and zero unused dependencies.

## Assumptions

- Feature 002 builds directly on Feature 001's Elm-style `AppState`, `GitHubClient`, and 2-pane
  TUI shell on branch `002-list-crud-organization`.
- `updateUserListsForItem` returns `lists { id name }` (verified empirically during Feature 001's
  live spike on GitHub.com).
- Sorting, manual reordering (`s`/`S`/`J`/`K`/`P`), fuzzy search (`/`), and export (`e`) remain
  out of scope for Feature 002 and are deferred to Phases 3–4.

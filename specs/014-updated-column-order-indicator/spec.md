# Feature Specification: Updated Column Date Accuracy & Repo Re-ordering Indicator UX

**Feature Branch**: `fix/updated-column-and-order-indicator`
**Created**: 2026-12-22
**Status**: Draft
**Input**: User description: "Fix Updated column date accuracy and improve repo re-ordering indicator UX."

## Clarifications

### Session 2026-12-22

- Q: Where and when should the repository order indicator be displayed in the Repos pane? (FR-008) → A: Combine Option A and Option B, and also move filter and selection indicators to the bottom-left border of the Repos pane: Top border strictly shows list name, count, and pagination only; bottom-left border shows the order indicator (hidden in default `GitHub Order`, compact badge only when sorted, reversed, or unsaved such as `Stars ↓` or `Custom *unsaved`) along with the filter badge and selection count.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Accurate Repository Last-Updated Date (Priority: P1)

As a user browsing my starred repositories in `gh-starry`, I want the `Updated` column (and sorting by `Updated`) to match the "Updated" date shown on GitHub.com so that I can accurately judge how recently a repository's code was actually updated.

**Why this priority**: Showing a date that contradicts GitHub.com (for example, showing today's date for an archived or dormant repository simply because someone starred it or commented on an issue) erodes trust in the table and makes sorting by `Updated` misleading.

**Independent Test**: Sync a list containing both recently pushed repositories and dormant repositories with recent non-code activity (e.g., new stars or issues), and verify that the `Updated` column date and `Updated` sort order match the last code-push date displayed on GitHub.com.

**Acceptance Scenarios**:

1. **Given** a starred repository whose last code push was on `2024-03-15` but whose metadata was modified on `2026-12-20` (e.g., via a new star or issue), **When** the repository is displayed in the Repos pane `Updated` column, **Then** the date shown is `2024-03-15` (matching GitHub.com's last-updated date).
2. **Given** a starred repository with no code pushes yet (e.g., an empty repository), **When** it is displayed in the Repos pane `Updated` column, **Then** the application gracefully falls back to the repository's metadata updated date instead of showing a blank or error.
3. **Given** multiple repositories in a view, **When** the user sorts by `Updated` (newest first or oldest first), **Then** repositories are ordered by their accurate last-updated (code push) timestamp rather than metadata modification time.
4. **Given** the user opens the Repo Details view or exports a list, **When** the repository's updated date is shown or exported, **Then** it reflects the same accurate last-updated date consistently across the application.

---

### User Story 2 - Self-Correcting Custom Order State on Manual Reorder (Priority: P1)

As a user manually reordering repositories in a Star List, I want the order status to automatically return to the default synced order when my manual moves restore the exact original GitHub order, rather than leaving a confusing "Custom" label with no unsaved changes.

**Why this priority**: Dragging/moving `repoA` below `repoB` and then moving `repoA` back above `repoB` leaves the list identical to GitHub's synced order. Showing `Custom` (without `*unsaved order`) tricks the user into thinking the list is still in a custom state and forces an unnecessary `z` (reset) keypress.

**Independent Test**: In a Star List with at least two repositories, move the first repository down one position (verify unsaved custom order state), then move it back up one position (verify the state automatically returns to the synced GitHub order with no unsaved indicator and no need to press `z`).

**Acceptance Scenarios**:

1. **Given** a Star List in its synced `GitHub Order`, **When** the user moves `repoA` down below `repoB`, **Then** the list enters an unsaved custom order state indicating unsaved changes.
2. **Given** that Star List where `repoA` was moved below `repoB`, **When** the user moves `repoA` back above `repoB` so the sequence matches the synced GitHub order exactly, **Then** the unsaved indicator clears AND the list's order state automatically reverts to `GitHub Order`.
3. **Given** a Star List in a sorted or reversed state (e.g., `Stars (descending)` or `GitHub Order (reversed)`), **When** the user presses `z` (reset), **Then** the list returns to `GitHub Order` and any staged unsaved order is cleared.
4. **Given** a Star List where the user makes multiple moves that still differ from the synced GitHub order, **When** the user views the list, **Then** it continues to show the unsaved custom order state until pushed (`p`), reset (`z`), or manually restored to the exact synced order.

---

### User Story 3 - Clean, Uncluttered Repos Pane Chrome & Bottom-Left Status Badges (Priority: P2)

As a user navigating Star Lists and reordering repositories, I want the Repos pane top border to show only the list name, count, and pagination, while dynamic status badges (non-default order, filter, and selection count) appear cleanly on the bottom-left border so that normal browsing is uncluttered and active states remain immediately obvious.

**Why this priority**: Showing `· GitHub Order`, filter badges, and selection counts in the top-left border title adds visual noise during normal browsing and competes with the list name and right-aligned pagination indicator on narrower terminals.

**Independent Test**: Navigate between default-ordered lists, dynamically sorted lists, manually reordered (unsaved) lists, filtered views, and multi-selected views at both standard and narrow terminal widths, and verify that the top border shows only list name, count, and pagination while the bottom-left border shows only active non-default order, filter, and selection badges.

**Acceptance Scenarios**:

1. **Given** a view in its default `GitHub Order` with no active filter and no selected repositories, **When** the user browses repositories, **Then** the top border displays only the list name, repository count, and pagination (when applicable), and the bottom-left border displays no order, filter, or selection badges.
2. **Given** a view with an active non-default sort (e.g., `Stars ↓`), reversed order, or unsaved manual reorder (e.g., `Custom *unsaved`), **When** the user views the Repos pane, **Then** a compact order badge appears on the bottom-left border of the Repos pane.
3. **Given** a view with an active filter query (editing or applied) and/or selected repositories, **When** the user views the Repos pane, **Then** the filter badge and selection count appear on the bottom-left border of the Repos pane alongside any non-default order badge, keeping the top border strictly limited to list name, count, and pagination.

---

### Edge Cases

- **Empty repository with null push timestamp**: Must fall back to the repository's metadata updated timestamp without error or blank cell.
- **Reordering a single-repo list**: Moving up/down is a no-op; order state remains `GitHub Order`.
- **Reordering after sorting**: If a user sorts by `Stars` (which stages a different order) and then manually moves repos until the sequence happens to match the synced GitHub order, the list should revert to `GitHub Order` and clear the dirty flag.
- **Reversing a custom order**: Reversing a custom order that results in matching the synced GitHub order should also be handled consistently.
- **All Stars / Uncategorized views**: These views cannot be manually reordered, only sorted; their sort indicator behavior must remain consistent with user Star Lists.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The application MUST source each repository's displayed `Updated` date from its last code-push timestamp, matching what GitHub.com displays as the repository's "Updated" date.
- **FR-002**: When a repository has no code-push timestamp (e.g., an empty repository with no commits), the application MUST fall back to the repository's metadata updated timestamp.
- **FR-003**: Sorting by `Updated` (both newest-first and oldest-first) MUST sort by the same accurate last-updated timestamp displayed in the `Updated` column.
- **FR-004**: Any other UI surface or export that displays a repository's updated date MUST use the same accurate timestamp for consistency.
- **FR-005**: When a manual reorder operation produces a repository sequence identical to the list's last-synced GitHub order, the application MUST clear the staged order AND automatically reset the list's order state to `GitHub Order`.
- **FR-006**: When a manual reorder operation produces a repository sequence that differs from the last-synced GitHub order, the application MUST mark the list as having an unsaved custom order.
- **FR-007**: Pressing `z` (reset) on a list with a non-default sort or staged custom order MUST continue to clear the staged order and reset the order state to `GitHub Order`.
- **FR-008**: The Repos pane top border MUST display strictly the list name, repository count, and right-aligned pagination indicator (when applicable), with no order, filter, or selection suffixes.
- **FR-009**: The Repos pane bottom-left border MUST display active status badges when present:
  - A compact order badge ONLY when the list is in a non-default order state (sorted, reversed, or unsaved custom order, e.g., `Stars ↓`, `Updated ↓`, `GitHub ↑`, `Custom *unsaved`); hidden completely when in default `GitHub Order`.
  - The filter badge (`[/query]` or `[/query_]`) when filtering is active or being edited.
  - The selection count badge (`[N selected]`) when one or more repositories are selected.

### Key Entities

- **Repository**: Represents a starred GitHub repository; its `updated` timestamp represents the last code-push date (with metadata-updated fallback when absent).
- **ListOrderState**: Represents the active ordering mode of a view (`GitHubOrder`, `GitHubOrderReversed`, `Sorted`, `Custom`) and whether a user Star List has unpushed staged order changes.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: For 100% of starred repositories with at least one commit, the `Updated` column date matches the last-updated date shown on GitHub.com.
- **SC-002**: Moving a repository down one slot and immediately back up one slot restores the exact `GitHub Order` state with zero unsaved indicators and zero extra keypresses required.
- **SC-003**: The Repos pane top border displays strictly list name, count, and pagination in 100% of views, and the bottom-left border displays zero badges in the default unfiltered, unselected `GitHub Order` state while clearly showing compact non-default order, filter, and selection badges when active.
- **SC-004**: All existing and newly added automated tests pass with zero warnings and zero regressions.

## Assumptions

- GitHub.com's "Updated" date on repository lists and Stars pages corresponds to the repository's last push timestamp (`pushedAt`), which is why repositories with recent stars/issues but no recent commits previously showed misleading dates.
- Existing keybindings (`J`/`K` or `Shift+Up`/`Shift+Down` for manual reorder, `s` for sort, `r` for reverse, `z` for reset, `p` for push) remain unchanged.

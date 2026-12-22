# Feature Specification: Right-Pane Pagination Placement & Sync Mutation Guard

**Feature Branch**: `fix/pagination-placement-and-sync-guard`  
**Created**: 2026-12-22  
**Status**: Draft  
**Input**: User description: "Move right-pane pagination to bottom-right and block mutations while sync is running. Requirements: Move the pagination details for the right pane from top-right to bottom-right to de-clutter the top side of the app. While sync is running, any functionality like the prompt for creating a new list or any mutation stuff should not come up."

## Clarifications

### Session 2026-12-22

- Q: When a user triggers a blocked mutation action while sync is running, should the app show a brief informational toast or silently ignore the keypress? → A: Option A — Show a brief informational toast (e.g., `"Sync in progress — mutations are disabled until sync finishes"`) when a blocked mutation key is pressed while syncing.
- Two-state sync UX approved:
  1. **First load (`SyncStatus::Loading` with no data loaded yet — `lists.is_empty() && repos.is_empty()`)**: Display a centered Sync modal/overlay (using the shared generic modal frame) showing the sync progress/message in one focal spot. Background panes (`Lists`, `Repos`, `Details`) stay quiet/blank with no empty-state prompts (`"No lists yet. Press 'n' to create one."`, `"No repositories in this view."`, `"No repository selected."`) and no duplicated `"Syncing..."` text inside panes. Keep `q` / `Ctrl+C` responsive so the user can quit cleanly during first-load sync.
  2. **Manual refresh (`r` while data is already loaded)**: No modal covering the panes so the user can keep browsing/reading. Sync status appears only in the top header bar (not duplicated in panes). Mutation guard (info toast on blocked keys) and `RibbonContext::Syncing` (hiding mutation hints) remain active until sync finishes.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Right-Pane Pagination in Bottom-Right Border (Priority: P1)

As a user browsing starred repositories in the right pane, I want the pagination indicator (e.g., `Page 1/4 · 1-25 of 92`) to appear in the bottom-right corner of the repositories pane border rather than the top-right corner, so that the top of the application feels clean and uncluttered.

**Why this priority**: Directly satisfies the first user requirement and immediately improves visual hierarchy at the top of the TUI.

**Independent Test**: Render the repositories pane with enough repositories to span multiple pages; verify the top border contains only the pane title/count (left-aligned) with no pagination text on the top-right, and the bottom-right border displays the pagination indicator.

**Acceptance Scenarios**:

1. **Given** the repositories pane contains multiple pages of repositories, **When** the pane is rendered, **Then** the pagination indicator appears right-aligned on the bottom border of the repositories pane, and the top-right border contains no pagination text.
2. **Given** the repositories pane has active bottom-left status badges (such as sort/order, filter query, or multi-select count) and multiple pages, **When** the pane is rendered at standard width, **Then** the bottom-left badges and bottom-right pagination indicator both render cleanly without overlapping.
3. **Given** the terminal width is narrow and bottom-left badges consume most of the bottom border width, **When** the pane is rendered, **Then** the bottom-right pagination indicator gracefully degrades to shorter formats (or hides if insufficient space remains) so it never collides with bottom-left badges.
4. **Given** the left pane (Star Lists) has multiple pages, **When** the application is rendered, **Then** the left pane's pagination placement remains unchanged.

---

### User Story 2 - Block All Mutations While Sync Is Running (Priority: P1)

As a user whose starred repositories and lists are currently syncing from GitHub, I want all mutating actions and mutation prompts (such as creating, editing, or deleting a list, managing repository list memberships, staging reorder changes, or pushing changes) to be blocked until sync finishes, so that I cannot accidentally trigger conflicting or invalid mutations against incomplete or in-flight data.

**Why this priority**: Directly satisfies the second user requirement and protects remote GitHub state from race conditions and confusing UX during initial or manual sync.

**Independent Test**: Put the application into the syncing state and dispatch every mutating action (create list, edit list, delete list, manage lists, move repo up/down, reverse order, reset order, push confirm, etc.); verify that no mutation modal opens, no staged reorder state changes, and no mutation side effects are emitted.

**Acceptance Scenarios**:

1. **Given** a sync is currently in progress (initial startup sync or manual refresh), **When** the user presses the key to create a new list, **Then** the create-list modal does not open, no mutation is initiated, and a brief informational toast is displayed (e.g., `"Sync in progress — mutations are disabled until sync finishes"`).
2. **Given** a sync is currently in progress, **When** the user triggers any other mutating action (edit list, delete list, manage repository memberships, reorder repositories, reverse/reset order, or push reordered list), **Then** no mutation modal opens, no local reorder state is modified, no remote mutation is dispatched, and the informational toast is displayed.
3. **Given** a first-load sync is in progress (`lists` and `repos` are both empty), **When** the application renders, **Then** a centered Sync modal/overlay displays the sync progress/message in one focal spot, background panes (`Lists`, `Repos`, `Details`) stay quiet/blank (no `"No lists yet. Press 'n' to create one."`, no `"No repositories in this view."`, no `"No repository selected."`, and no duplicated `"Syncing..."` text inside panes), and `q` / `Ctrl+C` remain responsive.
4. **Given** a manual refresh (`r`) is in progress while data is already loaded, **When** the application renders, **Then** no Sync modal covers the panes, sync status appears only in the top header bar, the bottom keybinding ribbon hides mutation hints (`n New`, `c Edit`, `d Delete`, `m Lists`, `p Push`, `s Sort`, `v Reverse`, `z Reset`, etc.) and shows only actions available during sync, and the user can continue browsing/reading while blocked mutations show the informational toast.
5. **Given** a sync is currently in progress, **When** the user performs read-only actions (scrolling, switching pane focus, resizing panes, opening help, filtering, or quitting), **Then** those read-only actions continue to work normally.
6. **Given** a sync completes (succeeds or fails and returns to idle/error state), **When** the user triggers a mutating action such as creating a new list, **Then** the mutation modal opens and functions normally, and the Lists pane empty state and bottom keybinding ribbon restore normal mutation hints.

---

### Edge Cases

- What happens when the repositories pane has only a single page or is empty? The bottom-right pagination indicator follows the existing single-page/empty visibility rules (no multi-page indicator shown on empty views; single-page or multi-page indicator placed on bottom-right when shown).
- What happens if a user attempts to confirm an already-open mutation modal while a sync is running? Confirmation MUST also be blocked during sync so no mutation effect can slip through.
- What happens if the terminal is resized while bottom-left badges and bottom-right pagination are both displayed? Available width for the bottom-right indicator MUST recalculate dynamically on every render based on current pane width and bottom-left badge width.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The repositories (right) pane MUST render its pagination indicator right-aligned on the bottom border instead of the top border.
- **FR-002**: The repositories (right) pane top border MUST display only the pane title/count (left-aligned) and MUST NOT display pagination text on the top-right.
- **FR-003**: Available horizontal width for the repositories pane's bottom-right pagination indicator MUST account for the rendered width of any bottom-left badges (e.g., sort/order, filter, selection count) so that bottom-left badges and bottom-right pagination never overlap.
- **FR-004**: While a sync is in progress, the application MUST block opening any mutation modal, including Create List, Edit List, Delete List, Manage Lists, and Push Confirmation.
- **FR-005**: While a sync is in progress, the application MUST block all in-memory reorder/staging mutations (moving repositories up/down, reversing list order, resetting staged order, and opening the sort picker if it mutates list order).
- **FR-006**: While a sync is in progress, the application MUST NOT emit any remote mutation side effects (create list, update list, delete list, update repository memberships, or push list order).
- **FR-007**: While a sync is in progress, triggering any blocked mutation action MUST display a brief informational toast explaining that mutations are disabled until sync finishes (e.g., `"Sync in progress — mutations are disabled until sync finishes"`).
- **FR-008**: During first-load sync (`SyncStatus::Loading` with no data loaded yet: `lists` empty and `repos` empty), the application MUST render a centered Sync modal/overlay (using the shared generic modal frame) displaying the sync progress/message, keep background panes (`Lists`, `Repos`, `Details`) quiet/blank with no empty-state prompts or duplicated `"Syncing..."` text, and keep `q` / `Ctrl+C` responsive.
- **FR-009**: During manual refresh (`SyncStatus::Loading` with data already loaded), the application MUST NOT cover the panes with a Sync modal, MUST show sync status only in the top header bar (not duplicated in panes), and MUST hide all mutation action hints (such as `n New`, `c Edit`, `d Delete`, `m Lists`, `p Push`, `s Sort`, `v Reverse`, `z Reset`) from the bottom keybinding ribbon, displaying only actions available during sync (such as navigation, `? Help`, `q Quit`).
- **FR-010**: While a sync is in progress, read-only navigation and utility actions (scrolling, pagination navigation, pane focus switching, pane resizing, help modal, quitting) MUST remain functional.
- **FR-011**: Once sync finishes (transitions out of the loading/syncing state), all blocked mutating actions, empty-state prompts, and bottom ribbon mutation hints MUST immediately become available again without requiring a restart.

### Key Entities *(include if feature involves data)*

- **Sync Status**: Application-level indicator of whether a GitHub data synchronization is currently active (`Loading`) versus inactive (`Idle` or `Error`).
- **Repositories Pane Border**: Visual frame of the right pane containing the top-left title, optional bottom-left status badges, and bottom-right pagination indicator.

## Assumptions

- The left pane (Star Lists) pagination placement is out of scope and remains unchanged.
- Existing pagination formatting tiers (`Page 1/4 · 1-25 of 92` → `P1/4 · 1-25/92` → `P1/4` → `1/4`) are reused for the bottom-right placement.
- Account switching and local file export are evaluated during clarification if needed; by default, only GitHub list/repo mutations and reorder staging are blocked during sync.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of rendered frames of the repositories pane show zero pagination text on the top border and display the pagination indicator on the bottom-right border whenever pagination applies.
- **SC-002**: At all supported terminal widths (from minimum 60 columns up to wide terminals), bottom-left badges and bottom-right pagination never overlap or truncate each other unexpectedly.
- **SC-003**: 100% of mutating actions dispatched while sync is running result in zero opened mutation modals, zero staged-order changes, zero emitted mutation effects, and an informational toast explaining that mutations are disabled while syncing.
- **SC-004**: 100% of rendered frames during first-load sync show a single centered Sync modal with quiet/blank background panes (zero empty-state prompts or duplicated `"Syncing..."` text), and 100% of rendered frames during manual refresh omit the Sync modal and hide mutation hints from the bottom keybinding ribbon.
- **SC-005**: 100% of read-only navigation and quit actions remain responsive while sync is running.

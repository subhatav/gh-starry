# Feature Specification: Unified Status Messaging, Explicit Sort/Reverse Feedback, and Reset Action Rename

**Feature Branch**: `feat/status-sort-and-reset-polish`
**Created**: 2026-12-21
**Status**: Draft
**Input**: User description: "Unified Status Messaging, Explicit Sort/Reverse Feedback, and Reset Action Rename"

## Clarifications

### Session 2026-12-21

- Q: Which collision-free keybinding should trigger the renamed Reset (discard staged order) action? -> A: `z` (bind Reset to `z` across keymap, ribbon, Help modal, and docs; `r` remains Refresh).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Unified, Modern Status Messaging (Priority: P1)

As a `gh-starry` user performing syncs, list edits, sorting, reordering, exports, or encountering errors, I want every status and feedback message in the top header bar to follow one consistent, modern visual style and formatting convention—without arbitrary square brackets around some messages and not others, and without inconsistent trailing periods.

**Why this priority**: Status messages are the primary feedback channel for every user action and background operation. Inconsistent punctuation and ad-hoc `[...]` wrappers make the interface feel unpolished and harder to scan at a glance.

**Independent Test**: Trigger each category of status feedback (loading/syncing, saving/in-flight mutation, informational notice, success confirmation, and error) and verify that every message renders through the same visual convention with zero square-bracket wrappers and zero trailing periods.

**Acceptance Scenarios**:

1. **Given** a user triggers a successful action (such as creating, updating, or deleting a Star List, pushing an order, exporting, or authenticating), **When** the confirmation appears in the header status area, **Then** it displays in the unified modern status style with a consistent semantic indicator, no surrounding `[` `]` brackets, and no trailing period.
2. **Given** a user triggers an informational notice (such as trying to reorder a virtual view, clearing a filter first, or having no changes to save), **When** the notice appears in the header status area, **Then** it uses the same unified formatting convention with no surrounding `[` `]` brackets and no trailing period.
3. **Given** an operation is in progress (such as saving a mutation or syncing repositories), **When** the in-progress status appears in the header status area, **Then** it uses the same unified status convention rather than wrapping some states in `[Saving...]` while leaving others unbracketed.
4. **Given** an error occurs (such as a sync error, mutation failure, export error, or browser launch error), **When** the error appears in the header status area, **Then** it renders in the unified error status style with no surrounding `[` `]` brackets and no trailing period.

---

### User Story 2 - Explicit Active Sort & Reverse Order Feedback (Priority: P1)

As a `gh-starry` user organizing a Star List, I want to see the active sort field and direction at all times—including the default order before I pick any sort—and I want reversing the list to explicitly tell me the resulting order in the status message so I never have to guess what Reverse will do or what order I just produced.

**Why this priority**: Without an explicit active sort indicator, pressing Reverse feels unpredictable—especially on a freshly loaded list or after multiple sorts/reversals. Clear, persistent sort state and explicit reverse feedback eliminate guesswork during list curation.

**Independent Test**: Open a user Star List in its default state, verify the active order indicator is visible, apply a sort (e.g., Name A -> Z), press Reverse, and verify both the persistent sort indicator and the status message explicitly reflect the reversed order (e.g., `Sorted by Name (Z -> A)`).

**Acceptance Scenarios**:

1. **Given** a user views a Star List before choosing any sort mode, **When** the repository list is displayed, **Then** the interface explicitly indicates the active default order (e.g., GitHub order) and direction/state so the user knows what reversing will invert.
2. **Given** a user sorts a Star List by `Name (A -> Z)`, **When** the user presses Reverse, **Then** the repository order is inverted, the persistent sort indicator updates to `Name (Z -> A)`, and the status message explicitly reports `Sorted by Name (Z -> A)`.
3. **Given** a user has reversed a sorted Star List to `Name (Z -> A)`, **When** the user presses Reverse again, **Then** the repository order returns to `Name (A -> Z)`, the persistent sort indicator updates to `Name (A -> Z)`, and the status message explicitly reports `Sorted by Name (A -> Z)`.
4. **Given** a user reverses a Star List that is in its default GitHub order (no sort mode chosen yet), **When** the user presses Reverse, **Then** the persistent sort indicator and the status message explicitly report the reversed default order (e.g., `GitHub order (reversed)`), and reversing a second time returns to `GitHub order` with matching status feedback.
5. **Given** a user manually reorders a repository (moving it up or down), **When** the manual move is applied, **Then** the persistent sort indicator updates to reflect custom/manual order (e.g., `Custom`), and pressing Reverse explicitly reports `Custom (reversed)` (or toggles back to `Custom`).
6. **Given** a user sorts by any of the five sort modes (`Stars`, `Updated`, `Name`, `Language`, `Starred Date`), **When** the user reverses that sort, **Then** every sort mode has a clear, human-readable reversed label (e.g., `Stars (ascending)`, `Updated (oldest first)`, `Name (Z -> A)`, `Language (Z -> A)`, `Starred Date (oldest first)`).

---

### User Story 3 - Rename "Undo" Staged Order to "Reset" with Collision-Free Keybinding (Priority: P2)

As a `gh-starry` user with an unsaved staged list order, I want the action that discards my staged order and restores GitHub's order to be named **Reset** everywhere—in the bottom action ribbon, Help modal, status messages, and documentation—and bound to a clean keybinding that does not collide with Refresh (`r`).

**Why this priority**: "Undo" implies step-by-step history reversal, whereas the action actually resets the entire staged list order back to GitHub's remote order. Naming it **Reset** sets accurate expectations and prevents confusion.

**Independent Test**: Stage a reorder on a user Star List, inspect the action ribbon and Help modal to confirm the action is labeled **Reset** with its collision-free keybinding, press the keybinding to discard the staged order, and confirm the status message reflects Reset while `r` still triggers Refresh.

**Acceptance Scenarios**:

1. **Given** a user has staged an unsaved order on a Star List, **When** viewing the bottom action ribbon, **Then** the discard action is labeled **Reset** (not "Undo") with its updated keybinding.
2. **Given** a user opens the Help modal (`?`), **When** reading the sorting/reordering section, **Then** the action is documented as **Reset** (not "Undo") with its updated keybinding, and Refresh remains bound to `r` with no conflict.
3. **Given** a user has staged an unsaved order on a Star List, **When** the user presses the Reset keybinding, **Then** the staged order is discarded, the list returns to GitHub's remote order, the active sort indicator resets to default GitHub order, and the status message confirms the reset in the unified format (e.g., `Reset order for "<list>"`).
4. **Given** a user presses `r`, **When** not in a modal or filter input, **Then** Refresh/Sync is triggered as before without colliding with Reset.

---

### Edge Cases

- **Reversing a list with fewer than 2 repositories**: Reversing a list with 0 or 1 repositories is a no-op and displays a clear informational status message (or no misleading "Sorted by ..." change) without marking the list dirty.
- **Reversing back to original GitHub order**: If a user reverses default GitHub order twice (or resets), the staged order matches GitHub's order and the unsaved/dirty indicator clears automatically.
- **Switching between Star Lists**: Each Star List tracks its own active sort/order label independently when staged, and switching to an unmodified list shows default GitHub order.
- **Virtual views (`All Starred`, `Uncategorized`)**: Virtual views cannot be sorted/reordered/pushed; their display clearly indicates their default order without implying staged reorder support, and attempting to reverse or reset shows a clean unified status message (no brackets, no trailing period).
- **Reset when already synced**: Pressing Reset on a list with no unsaved staged order is a safe no-op (or shows a clean unified notice) without errors.
- **Narrow terminal widths**: Long status messages and the persistent sort indicator degrade cleanly without panicking, wrapping awkwardly, or overlapping adjacent header zones.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: All transient status messages, in-progress indicators, sync summaries, and error messages rendered in the header status zone MUST pass through a single unified formatting and styling convention.
- **FR-002**: No status message in the header status zone may be wrapped in square brackets (`[...]`) unless brackets are part of literal user data (such as a list or repository name).
- **FR-003**: Status messages MUST NOT end with trailing periods (`.`); in-progress messages may use a consistent ellipsis or active indicator, while completed/informational/error messages MUST omit trailing periods.
- **FR-004**: Each status severity (in-progress/loading, info, success, error) MUST have a distinct, modern visual presentation (semantic glyph and color styling) applied consistently across all status origins.
- **FR-005**: The interface MUST display the active sort/order field and direction at all times for the active repository view, including the default order before any sort mode is selected.
- **FR-006**: Every supported sort mode (`Stars`, `Updated`, `Name`, `Language`, `Starred Date`) MUST define both a forward label and a reversed label (e.g., `Name (A -> Z)` and `Name (Z -> A)`).
- **FR-007**: Reversing the active Star List MUST update the active order state (toggling between forward and reversed for the active sort mode, default GitHub order, or custom manual order) and emit a unified status message explicitly stating the resulting order (e.g., `Sorted by Name (Z -> A)`).
- **FR-008**: Manually reordering a repository MUST update the active order state to indicate a custom order.
- **FR-009**: Resetting a staged order or successfully pushing/re-syncing a list MUST reset the active order state for that list back to the default GitHub order.
- **FR-010**: The staged-order discard action MUST be renamed from "Undo" to **Reset** across all user-facing surfaces (action ribbon, Help modal, status messages, documentation) and internal action/handler names.
- **FR-011**: The **Reset** action MUST be bound to `z` (case-insensitively normalized like other normal-mode keys) across the keymap, bottom action ribbon (`[z] Reset`), Help modal, and documentation, with zero collision with Refresh (`r`) or any existing keybinding.

### Key Entities

- **Status Message / Feedback**: A transient or live header status item with a semantic kind (Loading/In-Progress, Info, Success, Error) and normalized text body (no trailing period, no bracket wrapper).
- **Active List Order State**: Per-list representation of the current ordering semantics—Default (GitHub order), a specific Sort Mode, or Custom (manual reorder)—paired with a direction flag (normal vs. reversed) that produces an explicit human-readable label.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of status messages across sync, mutations, sort/reverse, reset, export, browser open, and errors render through the single unified header status formatter with 0 `[...]` wrappers and 0 trailing periods.
- **SC-002**: Users can identify the active sort field and direction at a glance in 100% of repository view states (default, sorted, reversed, and manually reordered) without opening a modal.
- **SC-003**: Every Reverse action produces an explicit status message naming the resulting order and direction for all 5 sort modes, default GitHub order, and custom manual order.
- **SC-004**: 0 occurrences of user-facing "Undo" remain for the staged-order reset action across the UI ribbon, Help modal, status messages, and README/docs, and Refresh (`r`) and Reset operate with 0 keybinding collisions.
- **SC-005**: All automated quality gates (formatting, strict lints, unit/integration test suite, unused dependency check) pass with 0 warnings and 0 failures.

## Assumptions

- **Reset keybinding**: Confirmed as `z` (bound across keymap, ribbon, Help modal, and docs; `r` remains Refresh).
- **Active sort indicator placement default**: Shown in the Repos pane title bar (e.g., `Repos · GitHub Order` or `Repos · Name (A -> Z)`) so it is always visible without crowding the 3-zone top header bar.
- **Unified status visual style default**: Clean semantic icon prefix (`+`/`OK` or clean Unicode glyph like `●` / `` / `` — using ASCII/Unicode glyphs consistent with the project's no-emoji rule) with bold semantic color and no `[...]` brackets.
- **Sort direction arrow**: Uses `->` consistently across Sort Picker, active sort indicator, and status messages.

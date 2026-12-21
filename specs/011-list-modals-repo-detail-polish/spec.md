# Feature Specification: Unified Star List Create/Edit & Details Modals and Compact Resizable Repo Detail Modal

**Feature Branch**: `feat/list-modals-and-repo-detail-polish`
**Created**: 2026-12-21
**Status**: Draft
**Input**: User description: "Unified Star List Create/Edit & Details Modals and Compact Resizable Repo Detail Modal: (1) Unified New / Edit Star List Form (DRY) supporting Name, Description, and Private/Public toggle; (2) List Details Modal showing full name, description, privacy status, and repo count; (3) Repo Details Modal Polish: tighter default size (~55-60% width with compact content-fit height), interactive keyboard resizing clamped to terminal bounds, and removal of topics."

## Clarifications

### Session 2026-12-21

- Q: Which keyboard shortcuts should resize the Repo Details modal (widen/narrow and grow/shrink)? → A: `[` / `]` to narrow/widen, `-` / `+` (and `=`) to shrink/grow height, and `0` to reset to the compact default size.
- Q: What should happen when the user presses `i` or `Enter` on the virtual "All Starred" entry in the Lists pane? → A: Show a concise read-only List Details modal for "All Starred" (name, short description "All your starred GitHub repositories", and total starred repository count).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Unified New and Edit Star List Form (Priority: P1)

As a user organizing my GitHub Star Lists, I want creating a new Star List to present the exact same multi-field form as editing an existing Star List—supporting Name, Description, and Private/Public visibility—so that I can configure a new list completely in one step without having to create it first and edit it afterward.

**Why this priority**: Currently, creating a list only prompts for a name, forcing users to perform a second edit action to set a description or mark a list as private. Unifying create and edit eliminates duplicate UI/input logic and delivers immediate workflow efficiency.

**Independent Test**: Open the New Star List modal from the Lists pane, enter a name and description, toggle Private/Public, submit, and verify the new list is created on GitHub with all three fields applied. Then open Edit Star List on an existing list and verify the form layout, field navigation, and submission behavior are identical.

**Acceptance Scenarios**:

1. **Given** focus is on the Lists pane, **When** the user presses the create-list key (`n`), **Then** a Star List form modal opens titled for creating a new list with three fields: Name (focused, empty), Description (empty), and Privacy (defaulting to Public).
2. **Given** the Star List form modal is open (in either Create or Edit mode), **When** the user presses `Tab` or `Shift+Tab` (or Up/Down navigation keys), **Then** focus cycles smoothly between Name, Description, and Privacy fields.
3. **Given** focus is on the Privacy field in either Create or Edit mode, **When** the user presses `Space`, **Then** the visibility toggles between Public and Private.
4. **Given** the user submits the Create Star List form with a non-empty name, optional description, and selected privacy setting, **When** the user presses `Enter`, **Then** the modal closes and the new Star List is created with the specified name, description, and privacy status.
5. **Given** the user submits the Create or Edit Star List form with an empty or whitespace-only name, **When** the user presses `Enter`, **Then** the modal stays open and displays an inline validation message without issuing a remote request.
6. **Given** focus is on a user-created Star List in the Lists pane, **When** the user presses the edit-list key (`c`), **Then** the same unified Star List form modal opens pre-populated with that list's current name, description, and privacy status.

---

### User Story 2 - Star List Details Modal (Priority: P2)

As a user browsing my Star Lists in the narrow sidebar, I want to open a List Details modal when focused on a Star List so that I can read its full untruncated name, full description, privacy status, and repository count without leaving the TUI.

**Why this priority**: Sidebar width is constrained, causing long list names to truncate and hiding list descriptions entirely. A dedicated read-only details modal provides instant visibility into list metadata.

**Independent Test**: Focus a Star List in the Lists pane, press `i` or `Enter`, and verify a centered modal displays the list's full name, full description (or a clear placeholder when empty), privacy status (Public/Private), and repository count. Press `Esc` or `q` to dismiss.

**Acceptance Scenarios**:

1. **Given** focus is on a user-created Star List in the Lists pane, **When** the user presses `i` or `Enter`, **Then** a List Details modal opens displaying the list's full name, full description, privacy status (Public or Private), and total repository count.
2. **Given** a Star List has no description (empty or absent), **When** the List Details modal is opened, **Then** the description area displays a clear muted placeholder (e.g., "No description").
3. **Given** focus is on the virtual "All Starred" entry in the Lists pane, **When** the user presses `i` or `Enter`, **Then** a concise read-only List Details modal opens showing the name "All Starred", the description "All your starred GitHub repositories", and the total starred repository count.
4. **Given** the List Details modal is open, **When** the user presses `Esc`, `q`, or `Enter`, **Then** the modal closes and returns focus to the Lists pane.
5. **Given** the List Details modal has a long description that exceeds the modal height, **When** the user presses `j`/`k` or `Down`/`Up`, **Then** the modal content scrolls smoothly.

---

### User Story 3 - Compact, Interactively Resizable Repo Details Modal without Topics (Priority: P2)

As a user inspecting a starred repository's details, I want the Repo Details modal to open at a cleaner, more compact default size without visual clutter from topics, and I want to resize the modal interactively with keyboard shortcuts when I need more or less room to read long descriptions.

**Why this priority**: The current 70% modal size feels oversized for typical repository metadata, topics add visual noise, and fixed dimensions prevent users from adapting the modal to varying terminal sizes and description lengths.

**Independent Test**: Open the Repo Details modal on a repository that has topics and a description. Verify it opens at ~55-60% width with compact content-fit height, does not display topics, and responds to keyboard resize shortcuts (widen, narrow, grow, shrink) while staying safely clamped within terminal bounds.

**Acceptance Scenarios**:

1. **Given** focus is on a repository in the Repos pane, **When** the user presses `i` or `Enter`, **Then** the Repo Details modal opens at a compact default size (55-60% of terminal width, height fitted tightly to content up to a sensible maximum) and does NOT display repository topics.
2. **Given** the Repo Details modal is open, **When** the user presses the widen or narrow shortcut, **Then** the modal width increases or decreases by a consistent step and re-centers cleanly.
3. **Given** the Repo Details modal is open, **When** the user presses the grow or shrink height shortcut, **Then** the modal height increases or decreases by a consistent step and re-centers cleanly.
4. **Given** the user resizes the Repo Details modal repeatedly toward minimum or maximum extremes, **When** the modal reaches the minimum readable size or the terminal boundary, **Then** dimensions clamp cleanly without panicking, clipping borders, or overflowing the terminal viewport.
5. **Given** the user resizes the terminal window while the Repo Details modal is open, **When** the next frame renders, **Then** the modal dimensions remain clamped within the new terminal bounds.
6. **Given** the Repo Details modal is open, **When** the user views its footer/hint bar, **Then** the resize shortcuts and close/scroll controls are clearly indicated.

---

### Edge Cases

- **Small terminal dimensions** (e.g., 40×12): All modals (Unified List Form, List Details, Repo Details) must clamp to available terminal dimensions without arithmetic underflow or panics.
- **Very long list name or description**: Text wraps cleanly inside List Details and scrolls when exceeding modal height; form inputs handle long text without crashing.
- **Focus-dependent `i` and `Enter` keybindings**: Pressing `i` or `Enter` in the Lists pane opens List Details; pressing `i` or `Enter` in the Repos pane opens Repo Details. Help modal and footer hints accurately reflect this.
- **Empty repository list or no selected list**: Attempting to open details when no item is selected is a safe no-op.
- **Modal resize state reset**: Closing and reopening Repo Details should behave predictably (either resetting to compact default or preserving session preference—documented in Clarifications/Assumptions).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The New Star List modal MUST present the exact same three-field form layout, field navigation, and validation behavior as the Edit Star List modal: Name (required text), Description (optional text), and Privacy (Public/Private toggle).
- **FR-002**: Creating a new Star List MUST submit Name, Description (omitting/sending null when empty), and Privacy (`isPrivate`) to GitHub in a single creation request.
- **FR-003**: The Create and Edit Star List modals MUST share a single unified state representation and rendering path (DRY), parameterized by mode (Create vs. Edit) rather than duplicating form rendering or input-handling logic.
- **FR-004**: Opening the List Details modal when focused on a Star List in the Lists pane MUST display the list's full name, full description (or a muted placeholder when empty), privacy status (Public or Private), and repository count. When focused on the virtual "All Starred" entry, it MUST display a concise read-only summary with name "All Starred", description "All your starred GitHub repositories", and total starred repository count.
- **FR-005**: The `i` and `Enter` keybindings MUST be focus-aware: opening List Details when focused on the Lists pane and opening Repo Details when focused on the Repos pane.
- **FR-006**: The List Details modal MUST support vertical scrolling for long descriptions and dismiss cleanly via `Esc`, `q`, or `Enter`.
- **FR-007**: The Repo Details modal MUST NOT display repository topics.
- **FR-008**: The Repo Details modal MUST open at a compact default width of 55-60% of the terminal width (e.g., 58%) and a compact height fitted to its content (bounded by a sensible minimum and maximum percentage of terminal height).
- **FR-009**: The Repo Details modal MUST support interactive keyboard resizing while open: `[` to narrow width, `]` to widen width, `-` to shrink height, `+` or `=` to grow height, and `0` to reset to the compact default size.
- **FR-010**: Interactive resizing of the Repo Details modal MUST clamp width and height strictly within safe minimum readable dimensions and the current terminal viewport bounds so rendering never overflows or panics.
- **FR-011**: The Help modal and modal footer hints MUST be updated to document the focus-aware `i`/`Enter` details behavior and the Repo Details resize keybindings.

### Key Entities

- **Star List Form State (Unified)**: Represents the active create-or-edit Star List modal, holding the mode (Create vs. Edit with target `list_id`), editable `name`, editable `description`, `is_private` flag, currently focused field (`Name`, `Description`, `Privacy`), and optional inline validation error.
- **List Details View**: Read-only metadata snapshot for a focused Star List: full name, optional description, privacy status, repository count, and vertical scroll offset.
- **Repo Detail Modal Geometry**: Width and height sizing state for the Repo Details modal (defaulting to compact 55-60% width and content-fit height, with interactive deltas/overrides clamped to terminal bounds).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Users can create a new Star List with a Name, Description, and Private/Public setting in a single modal interaction (0 follow-up edit actions required).
- **SC-002**: Create and Edit Star List share 100% of their form layout, field navigation, and validation code path with zero duplicated form widgets.
- **SC-003**: Users focused on any Star List can inspect its full untruncated name, description, privacy status, and repo count in 1 keystroke (`i` or `Enter`).
- **SC-004**: Repo Details modal opens at 55-60% width with compact content-fit height and renders zero topic badges/lines.
- **SC-005**: Users can interactively widen, narrow, grow, and shrink the Repo Details modal via keyboard shortcuts across any terminal size from 40×12 upward with zero panics or border clipping.
- **SC-006**: All four project quality gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) pass with zero warnings or failures.

## Assumptions

- GitHub's `createUserList` GraphQL mutation accepts `name`, optional `description`, and `isPrivate` fields (standard GitHub GraphQL schema for `CreateUserListInput`).
- Default resize step for Repo Details modal is a smooth, noticeable increment (e.g., 5% or 4 columns / 2 rows per keypress), and closing/reopening resets to the compact default (with `0` also resetting while open).

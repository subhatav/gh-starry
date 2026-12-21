# Feature Specification: Full Star List Editing, macOS-Friendly Shortcuts, and Top-Bar Mode Badges

**Feature Branch**: `feat/edit-list-and-mode-badges`  
**Created**: 2026-12-21  
**Status**: Draft  
**Input**: User description: "Full Star List Editing, macOS-Friendly Shortcuts, and Top-Bar Mode Badges"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Full Star List Editing (Name, Description, Privacy) (Priority: P1)

As a user organizing my GitHub Star Lists in the TUI, I want to edit a Star List's **Name**, **Description**, and **Private/Public** visibility from the Edit List modal (triggered by `c`), so that I can manage all list metadata supported by GitHub without leaving the terminal.

**Why this priority**: Currently the Edit List modal only edits the list's name and drops or ignores description and privacy. Supporting all three fields completes list management and ensures the TUI faithfully reflects and updates GitHub Star List metadata.

**Independent Test**: Can be fully tested by opening the Edit List modal on an existing Star List, verifying all three fields are pre-populated with the list's current values, modifying each field (name, description, and privacy toggle), submitting, and verifying the updated values are persisted and reflected in the UI.

**Acceptance Scenarios**:

1. **Given** a Star List with an existing name, description, and privacy setting (public or private), **When** the user opens the Edit List modal (`c`), **Then** the modal displays three editable fields pre-populated with the list's current Name, Description, and Private/Public state.
2. **Given** the Edit List modal is open, **When** the user navigates between fields (e.g., `Tab` / `Shift+Tab` or `Up` / `Down`), edits the Name and Description, toggles the Private/Public setting (e.g., `Space`), and presses `Enter`, **Then** the application submits all three values to GitHub and updates the local list state upon success.
3. **Given** the Edit List modal is open and the Name field is empty or whitespace-only, **When** the user presses `Enter`, **Then** submission is prevented and a clear validation message is shown without making a remote request.
4. **Given** the Edit List modal is open and the user clears the Description field (empty string), **When** the user submits, **Then** the list's description is cleared on GitHub and in local state.
5. **Given** the user syncs Star Lists from GitHub, **When** lists are fetched, **Then** each list's `isPrivate` visibility and `description` are accurately fetched and stored in the application state.
6. **Given** the Edit List modal is open, **When** the user presses `Esc`, **Then** the modal closes without saving changes or making any remote request.

---

### User Story 2 - macOS-Friendly Keybinding Labels & Universal Pagination (Priority: P2)

As a macOS user on a MacBook without dedicated `PgUp`/`PgDn` keys and with an `Option` key instead of `Alt`, I want keybinding hints to display `Opt+↑/↓` on macOS and I want universal pagination shortcuts that work on compact keyboards, so that I can reorder and page through repositories without guessing or needing an external keyboard.

**Why this priority**: MacBook keyboards lack standalone `PgUp`/`PgDn` keys and label the modifier `Option` (`Opt`). Displaying `Alt+↑/↓` and only advertising `PgUp`/`PgDn` creates friction for macOS users.

**Independent Test**: Can be tested by checking rendered keybinding labels in the bottom bar and Help modal (`?`) for platform-appropriate modifier labels (`Opt+↑/↓` on macOS, `Alt+↑/↓` on non-macOS) and by triggering page-down / page-up actions with the new universal pagination shortcuts as well as existing `PgUp`/`PgDn`.

**Acceptance Scenarios**:

1. **Given** the application is running on macOS, **When** the bottom keybinding bar or Help modal (`?`) renders reorder hints, **Then** it displays `Opt+↑/↓` instead of `Alt+↑/↓`.
2. **Given** the application is running on a non-macOS platform (e.g., Linux or Windows), **When** the bottom keybinding bar or Help modal (`?`) renders reorder hints, **Then** it continues to display `Alt+↑/↓`.
3. **Given** the repository list has more rows than fit in the visible viewport, **When** the user presses `Ctrl+d` (or `PgDn`), **Then** the selection advances by one page (clamped to the last item).
4. **Given** the repository list is scrolled past the first item, **When** the user presses `Ctrl+u` (or `PgUp`), **Then** the selection moves back by one page (clamped to the first item).
5. **Given** the user opens the Help modal (`?`), **When** viewing navigation shortcuts, **Then** both the universal pagination shortcuts (`Ctrl+u` / `Ctrl+d`) and `PgUp` / `PgDn` are accurately documented.

---

### User Story 3 - Top-Bar Mode Badges for Unsaved Order & Selection Mode (Priority: P1)

As a user working in Selection Mode or Unsaved Order Mode, I want active modes to be surfaced as distinct, high-contrast status pills/badges in the **Top Header Bar** (`● N SELECTED`, `● UNSAVED ORDER`) while keeping the **Bottom Keybinding Ribbon** uncluttered and showing relevant working actions, so that I always have clear visual awareness of active modes without losing visibility of working shortcuts like `Enter` or `i`.

**Why this priority**: Currently, entering Selection Mode or Unsaved Order Mode crowds the bottom ribbon and hides working shortcuts (`Enter`/`i`), making the UI feel cramped and hiding available actions. Moving mode status to top-bar pills creates a cleaner, modern TUI layout.

**Independent Test**: Can be tested via terminal snapshot/rendering tests verifying that: (a) when neither mode is active, no mode pills appear in the top header; (b) when items are selected, `● N SELECTED` appears in the top header and the bottom ribbon shows mode actions (`[m] Assign`, `[Esc] Clear`) alongside core working actions (`[Enter] Open`, `[i] Detail`); (c) when unsaved reorder changes exist, `● UNSAVED ORDER` appears in the top header and the bottom ribbon shows `[p] Push`, `[u] Undo` alongside core working actions; and (d) when both modes are active simultaneously, both pills render cleanly without overlapping or truncating the app title or account info on standard terminal widths.

**Acceptance Scenarios**:

1. **Given** no repositories are selected and no reorder changes are staged, **When** the Top Header Bar renders, **Then** no mode badges are displayed.
2. **Given** one or more repositories are selected (`N > 0`), **When** the Top Header Bar renders, **Then** a high-contrast `● N SELECTED` badge is displayed in the top header bar.
3. **Given** a Star List has unsaved staged reorder changes, **When** the Top Header Bar renders, **Then** a high-contrast `● UNSAVED ORDER` badge is displayed in the top header bar.
4. **Given** both Selection Mode and Unsaved Order Mode are active simultaneously, **When** the Top Header Bar renders, **Then** both `● N SELECTED` and `● UNSAVED ORDER` badges are displayed cleanly without colliding with the app title or right-aligned metadata.
5. **Given** Selection Mode or Unsaved Order Mode is active, **When** the Bottom Keybinding Ribbon renders, **Then** it remains uncluttered and displays the mode's primary actions (`[m] Assign`, `[Esc] Clear` for selection; `[p] Push`, `[u] Undo` for unsaved order) alongside relevant working actions (such as `[Enter] Open` and `[i] Detail`).
6. **Given** the terminal width is narrow (e.g., 80 columns), **When** mode badges are active, **Then** the Top Header Bar degrades gracefully without panicking or corrupting layout boundaries.

---

### Edge Cases

- What happens when editing a Star List whose description is currently empty/null on GitHub? The Description input starts empty and can be left empty or populated.
- What happens if a user toggles privacy on a Star List and the GitHub mutation fails (e.g., network error or rate limit)? The modal or status bar surfaces the error clearly and local state is not corrupted.
- What happens when `Ctrl+d` or `Ctrl+u` is pressed while a modal (such as Edit List, Create List, Help, or Repo Detail) is open? Modal input handling takes precedence; `Ctrl+d` / `Ctrl+u` must not scroll the background repo list while a modal is active.
- What happens when `Ctrl+d` or `Ctrl+u` is pressed while the sidebar (Views or Lists pane) is focused? Pagination applies to the currently focused list or repo list without panicking on empty lists.
- What happens when a user enters Selection Mode while in an Unsaved Order state and presses `Esc`? Pressing `Esc` clears selection first (standard precedence) without silently discarding staged reorder changes.
- What happens on very narrow terminals (< 80 cols) when both `● N SELECTED` and `● UNSAVED ORDER` badges plus sync status are active in the top header? Higher-priority badges remain visible or truncate safely without overflow or panic.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The application MUST fetch and store each Star List's `isPrivate` visibility flag and `description` during Star List synchronization.
- **FR-002**: The Edit List modal (`c`) MUST present three editable fields pre-populated from the selected Star List: **Name** (text input), **Description** (text input), and **Private** (boolean toggle: Public / Private).
- **FR-003**: Users MUST be able to navigate between fields in the Edit List modal using keyboard shortcuts (`Tab`, `Shift+Tab`, `Up`, `Down`), edit Name and Description, toggle Private/Public with `Space`, submit with `Enter`, and cancel with `Esc`.
- **FR-004**: Submitting the Edit List modal MUST validate that Name is non-empty (after trimming) and send all three fields (`listId`, `name`, `description`, `isPrivate`) to GitHub's `updateUserList` mutation, updating local state upon success.
- **FR-005**: Keybinding hints for reordering MUST display `Opt+↑/↓` on macOS and `Alt+↑/↓` on all other platforms, consistently across both the Bottom Keybinding Ribbon and the Help modal (`?`).
- **FR-006**: The application MUST support `Ctrl+d` (page down) and `Ctrl+u` (page up) as universal pagination shortcuts alongside `PgDn` and `PgUp`, and MUST document them in the Help modal (`?`).
- **FR-007**: When Selection Mode is active (`selected_repos.len() > 0`), the Top Header Bar MUST display a high-contrast `● N SELECTED` status pill.
- **FR-008**: When Unsaved Order Mode is active (staged reorder changes exist), the Top Header Bar MUST display a high-contrast `● UNSAVED ORDER` status pill.
- **FR-009**: When Selection Mode and/or Unsaved Order Mode are active, the Bottom Keybinding Ribbon MUST remain uncluttered and continue displaying relevant working actions (such as `[Enter] Open` and `[i] Detail`) alongside the active mode's primary actions (`[m] Assign`, `[Esc] Clear`, `[p] Push`, `[u] Undo`).
- **FR-010**: All state transitions for Edit List multi-field editing, universal pagination, and mode badge state MUST follow the Elm/TEA architecture (`State -> Action -> pure update() -> view()`), with zero panics and zero unnecessary allocations in `view()`.

### Key Entities

- **StarList**: Represents a GitHub Star List with `id`, `name`, `description` (optional string), `is_private` (boolean), and item membership.
- **EditListModalState**: Represents the active multi-field editing session for a Star List, tracking `list_id`, `name` buffer, `description` buffer, `is_private` boolean, and `focused_field` (`Name` | `Description` | `Privacy`).
- **ModeBadge**: Visual status pill rendered in the Top Header Bar representing active transient modes (`Selection(usize)` and `UnsavedOrder`).

### Assumptions

- **Create List modal (`n`)**: Creating a new list currently only prompts for a name (with `isPrivate: false`). Expanding Create List to also include Description and Privacy is optional unless requested; by default, this feature focuses on Edit List (`c`) while keeping `CREATE_USER_LIST_MUTATION` compatible.
- **Pagination keybindings**: `Ctrl+d` / `Ctrl+u` are chosen as the universal pagination shortcuts (matching standard Vim/terminal conventions and avoiding conflicts with letter-based navigation or search), alongside existing `PgUp` / `PgDn`.
- **macOS modifier label**: `Opt+↑/↓` is used as the macOS label (clear ASCII-safe modifier name paired with the existing `↑/↓` arrows).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Users can edit a Star List's Name, Description, and Privacy setting in a single modal interaction, with 100% of fields accurately pre-populated from GitHub and persisted on submit.
- **SC-002**: On macOS, 0 occurrences of `Alt+` remain in user-facing keybinding hints (Bottom Ribbon and Help modal); `Opt+` is displayed consistently.
- **SC-003**: Users on keyboards without `PgUp`/`PgDn` can page up and down through any repository list using `Ctrl+u` / `Ctrl+d` with identical paging behavior to `PgUp` / `PgDn`.
- **SC-004**: When Selection Mode or Unsaved Order Mode is active, the corresponding status pill (`● N SELECTED` / `● UNSAVED ORDER`) is visibly rendered in the Top Header Bar, and core working actions (`Enter`, `i`) remain visible in the Bottom Keybinding Ribbon.
- **SC-005**: All 4 mandatory project quality gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) pass with zero warnings or regressions.

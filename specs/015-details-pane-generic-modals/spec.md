# Feature Specification: Repo Details Pane Resizing, Restored Modal Topics, and Generic Modal Behavior

**Feature Branch**: `refactor/details-pane-and-generic-modals`  
**Created**: 2026-12-22  
**Status**: Draft  
**Input**: User description: "Fix the mistake from the last release where resizing was added to the Repo Details Modal instead of the Repo Details Pane. Clearly distinguish the two places where Repo Details appear: Repo Details Modal (small window opened via Enter or i) displays all repository details including restored topics; Repo Details Pane (bottom pane always visible when surfing repos) displays only details not shown in other panes (such as list memberships and full description fitting the current height) and supports interactive resizing. Drive most modals with the same generic behavior and simplify modal resizing."

## Clarifications

### Session 2026-12-22

- Q: Which keybindings should resize (shrink / grow / reset) the bottom Repo Details Pane in the main workspace? → A: `{` / `}` (`Shift+[` and `Shift+]`) to shrink/grow the bottom Repo Details Pane, and `|` (`Shift+\`) to reset both pane resizes (left/right sidebar width and bottom Repo Details Pane height) to their defaults.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Resize the Bottom Repo Details Pane to Read Full Descriptions (Priority: P1)

As a user browsing my starred repositories, I want the always-visible bottom Repo Details Pane to show only information that is not already visible in the sidebar or repository table—specifically which Star Lists the repository belongs to and its full description—and I want to resize this bottom pane vertically so I can read longer descriptions without opening a modal.

**Why this priority**: This directly fixes the core usability regression from the previous release where resizing was accidentally placed on the modal instead of the persistent bottom pane, and removes redundant metadata clutter from the bottom pane.

**Independent Test**: Can be tested by navigating through repositories with short, long, and missing descriptions, verifying that only list memberships and the description appear in the bottom pane (no redundant stars, language, URL, or updated date already shown in the repos table), and resizing the bottom pane taller and shorter to verify more or fewer wrapped description lines become visible.

**Acceptance Scenarios**:

1. **Given** a repository is highlighted in the main workspace, **When** the bottom Repo Details Pane renders, **Then** it displays the repository's Star List memberships and its wrapped description, and omits fields already displayed in the repository table (such as star count, primary language, and updated date).
2. **Given** a repository has a multi-line description that exceeds the default height of the bottom Repo Details Pane, **When** the user increases the height of the bottom Repo Details Pane, **Then** the pane expands vertically, the repository table above shrinks proportionally, and additional wrapped lines of the description become visible.
3. **Given** the bottom Repo Details Pane has been expanded, **When** the user decreases its height, **Then** the pane shrinks vertically down to its minimum height bound without collapsing or corrupting the layout, and the repository table regains the freed vertical space.
4. **Given** the bottom Repo Details Pane has been resized, **When** the user resets its height, **Then** it returns to its default compact height.
5. **Given** the terminal window is resized to a small height, **When** the layout renders, **Then** the bottom Repo Details Pane height is safely clamped so the header, repository table, bottom pane, and keybinding ribbon all remain readable without overlap or crashes.

---

### User Story 2 - View Complete Repository Details Including Topics in the Repo Details Modal (Priority: P1)

As a user inspecting a repository in depth, I want the Repo Details Modal (opened via `Enter` or `i`) to display all repository metadata—including its topics, which were previously removed—in a clean, readable, content-fitted popup without complex manual modal resizing controls.

**Why this priority**: Users rely on the Repo Details Modal as the comprehensive view for a repository (including topics, URL, stats, list memberships, and full description). Restoring topics fixes a direct regression, and removing unnecessary modal resizing simplifies the interface.

**Independent Test**: Can be tested by pressing `Enter` or `i` on a repository that has topics, verifying all repository fields (including topics) are displayed, scrolling through long content with `j`/`k`, and verifying that bespoke modal resize controls are no longer required or displayed.

**Acceptance Scenarios**:

1. **Given** a repository has one or more GitHub topics, **When** the user opens the Repo Details Modal (`Enter` or `i`), **Then** the modal displays all repository details—name, stats (stars, language, updated date), URL, Star List memberships, topics, and full description.
2. **Given** a repository has no topics, **When** the user opens the Repo Details Modal, **Then** the modal renders cleanly without an empty or broken topics section.
3. **Given** the Repo Details Modal is open, **When** the content exceeds the modal's viewport height, **Then** the user can scroll vertically (`j`/`k` or arrow keys) to read the entire content and dismiss the modal with standard close keys (`Esc`, `q`, `Enter`, or `i`).
4. **Given** the Repo Details Modal is open, **When** the user views its footer hints, **Then** it presents standard scroll/close/open-in-browser hints without complex width/height modal resizing hints.

---

### User Story 3 - Consistent Generic Behavior Across Modals (Priority: P2)

As a user interacting with different dialogs in the TUI (such as Repo Details, List Details, Help, Push Preview, Account Switcher, Export, and List management forms), I want modals to share a consistent, predictable look and behavior—centered framing, content-aware sizing, safe terminal clamping, scrolling when content overflows, and uniform dismissal—without per-modal resizing complexity.

**Why this priority**: Unifying modal behavior reduces visual inconsistency, eliminates duplicated sizing/layout bugs across dialogs, and removes over-engineered modal resizing state.

**Independent Test**: Can be tested by opening each modal type across standard and narrow/short terminal sizes and verifying consistent border styling, centering, content-fit sizing, overflow scrolling, and `Esc` dismissal.

**Acceptance Scenarios**:

1. **Given** any standard modal is opened, **When** it renders on a normal or constrained terminal, **Then** it is centered, sized to fit its content within safe viewport bounds, and never overflows or panics on small terminals.
2. **Given** any scrollable informational modal (such as Repo Details, List Details, or Help) has content taller than the available modal viewport, **When** the user presses scroll keys, **Then** scrolling behaves identically and clamps cleanly at the top and bottom bounds.
3. **Given** any modal is open, **When** the user presses `Esc`, **Then** the modal closes cleanly and returns focus to the underlying workspace without altering unrelated UI state.
4. **Given** modal resizing has been simplified/removed, **When** the user interacts with modals, **Then** no modal retains separate per-modal width/height resize state or resize keybindings.

---

### Edge Cases

- What happens when a repository has no description and belongs to no Star Lists? The bottom Repo Details Pane displays clear, subtle placeholder text (e.g., no lists / no description) without wasting vertical space or showing blank chrome.
- What happens when a repository belongs to many Star Lists that exceed one line in the bottom Repo Details Pane? List memberships wrap or truncate cleanly within the pane width without overflowing borders.
- What happens when the user is focused on the sidebar (Lists pane) rather than the Repos pane? The bottom Repo Details Pane continues to reflect the currently highlighted repository (or shows an appropriate empty state if no repository is selected) and remains safely bounded.
- What happens when a repository has many topics (e.g., 10+ topics) in the Repo Details Modal? Topics wrap cleanly across lines inside the modal width without clipping or overflowing.
- What happens when the terminal is very small (e.g., 40×12)? Both the resized bottom Repo Details Pane and any open modal clamp safely to minimum usable dimensions without panicking or hiding the active content completely.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The bottom Repo Details Pane MUST display only repository details not already shown in the other main panes: specifically the repository's Star List memberships and its description, omitting redundant fields such as star count, primary language, URL, and updated date.
- **FR-002**: The bottom Repo Details Pane MUST wrap the repository description across as many lines as fit within its current height.
- **FR-003**: Users MUST be able to interactively resize the bottom Repo Details Pane in the main workspace using `{` to shrink and `}` to grow its vertical height, and press `|` to reset both workspace pane sizes (left/right sidebar width and bottom Repo Details Pane height) back to their defaults.
- **FR-004**: The bottom Repo Details Pane height MUST be clamped to safe minimum and maximum bounds relative to the current terminal height so that the repository table above remains usable and small terminals never panic or corrupt layout.
- **FR-005**: The Repo Details Modal (opened via `Enter` or `i`) MUST display all repository details, including restoring repository topics alongside name, stats, URL, Star List memberships, and full description.
- **FR-006**: When a repository has no topics, the Repo Details Modal MUST omit or gracefully hide the topics section rather than displaying empty formatting.
- **FR-007**: Interactive manual width/height resizing MUST be removed from the Repo Details Modal (and not added to other modals); modals MUST instead use automatic content-aware sizing clamped to safe viewport bounds.
- **FR-008**: Standard modals across the application MUST share a unified generic modal behavior for centering, border framing, content-aware sizing, terminal-bound clamping, overflow scrolling (for scrollable modals), and consistent dismissal (`Esc`).
- **FR-009**: The Help modal and bottom keybinding ribbon MUST accurately reflect the new Repo Details Pane resize keybindings and MUST NOT advertise removed modal resize keybindings.

### Key Entities

- **Repo Details Pane**: The persistent bottom panel in the main workspace displaying non-redundant repository details (Star List memberships and wrapped description) with user-adjustable vertical height.
- **Repo Details Modal**: The full-detail overlay opened on demand (`Enter` or `i`) showing complete repository metadata, including restored topics, with automatic content-fit sizing and vertical scrolling.
- **Generic Modal Frame**: The shared modal presentation and interaction behavior (centered layout, content-fit sizing within viewport bounds, rounded border framing, optional scrolling, and consistent `Esc` dismissal) used across application modals.

## Assumptions

- The bottom Repo Details Pane resize keybindings (`{` / `}` to shrink/grow) pair visually with the existing sidebar horizontal resize keys (`[` / `]`), and `|` resets both pane resizes (sidebar width and bottom pane height) without conflicting with other workspace keybindings (such as `z` for order reset).
- The bottom Repo Details Pane's resized height persists for the duration of the TUI session (in memory, consistent with sidebar width resizing and the constitution's no-local-persistence principle).
- Interactive modals with specialized input controls (such as text entry forms, multi-select list assignment checklists, or account pickers) retain their specialized inner input handling while adopting the shared generic outer modal framing, centering, sizing bounds, and `Esc` dismissal.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Users can read at least 3× more description lines in the bottom Repo Details Pane after expanding it compared to its default compact height on a standard 24-row terminal.
- **SC-002**: 100% of fields shown in the bottom Repo Details Pane are non-redundant with the repository table columns (zero duplication of star count, primary language, or updated date).
- **SC-003**: 100% of repositories with GitHub topics display their topics in the Repo Details Modal, and 0% of repositories without topics show broken or empty topic placeholders.
- **SC-004**: All standard modals render without layout overflow or crashes across terminal sizes down to 40×12, with zero per-modal manual resize state remaining.
- **SC-005**: All automated formatting, linting, unit/rendering tests, and dependency hygiene checks pass with zero warnings.

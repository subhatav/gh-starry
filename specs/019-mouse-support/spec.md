# Feature Specification: First-Class Mouse Support with Keyboard-First Ergonomics

**Feature Branch**: `feat/mouse-support`  
**Created**: 2026-12-23  
**Status**: Draft  
**Input**: User description: "First-class mouse support with keyboard-first ergonomics. Add intuitive mouse interaction across the TUI so modern users can navigate and interact naturally without memorizing every shortcut. Keep keyboard navigation and shortcuts as the primary, uncompromised workflow (mouse support must complement, never degrade, keyboard ergonomics or terminal text selection expectations). Leave the exact scope of mouse gestures (click, double-click, scroll, drag/resize, hover) for clarify. Note: ThemePalette already includes semantic hover_bg, hover_fg, active_press_bg, and active_press_fg tokens if hover/press feedback is chosen during clarify."

## Clarifications

### Session 2026-12-23

- Q: Which mouse gestures should be in scope beyond single-click and mouse-wheel scrolling? → A: Strict Minimal (Click + Scroll only — no double-click, no hover/press highlights, no drag-to-resize).
- Q: How should mouse clicks and wheel scrolling behave when a modal dialog is open? → A: Select + Scroll + Backdrop Dismiss — click items in list modals, wheel scroll modal content, and click outside to dismiss non-blocking modals (while keeping destructive/sync-blocking modals guarded).
- Q: How should terminal text selection and mouse-capture toggling work? → A: Always-on mouse capture + Help tip — rely on standard terminal `Shift`/`Option`+drag for native text selection; no extra toggle keybinding.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Point-and-Click & Scroll Navigation Across Main Panes (Priority: P1)

A user browsing their starred repositories and Star Lists wants to click directly on panes, list items, repository rows, and pagination or header controls, and scroll naturally with a mouse wheel or trackpad, without needing to memorize keyboard navigation chords first.

**Why this priority**: Direct clicking and scrolling across the primary workspace (Star Lists sidebar, repository table, details pane) is the foundational expectation of mouse support and delivers immediate usability for modern terminal users.

**Independent Test**: Can be fully tested by clicking items in the Star Lists pane, clicking repository rows in the main table, scrolling each pane with the mouse wheel, and confirming that focus, selection, and scroll offsets update accurately while keyboard navigation immediately continues from the newly selected item.

**Acceptance Scenarios**:

1. **Given** the main workspace is displayed with Star Lists and repositories loaded, **When** the user clicks a Star List entry in the sidebar, **Then** focus moves to the Star Lists pane, that list becomes selected, and the repository view updates to display its contents.
2. **Given** the repository list is displayed, **When** the user clicks a repository row, **Then** focus moves to the repository pane and that row becomes the active selection, updating the details pane accordingly.
3. **Given** the pointer is positioned over a scrollable pane (Star Lists, repository table, or details pane), **When** the user scrolls the mouse wheel up or down, **Then** that pane scrolls smoothly without requiring a prior click to focus it, and subsequent keyboard navigation starts cleanly from the current selection.
4. **Given** the user has just clicked or scrolled with the mouse, **When** the user immediately presses any keyboard shortcut (such as arrow keys, `j`/`k`, filter, sort, or modal shortcuts), **Then** keyboard input responds identically to a keyboard-only session with zero lag, stuck state, or focus confusion.

---

### User Story 2 - Mouse Interaction in Modals & Overlays (Priority: P2)

A user who opens a modal dialog (such as Help, Theme Picker, Sort, Filter, List Management, Repo Details, Export, or Confirmation prompts) wants to interact with modal options, scroll long modal content, and dismiss or confirm dialogs using the mouse as naturally as with the keyboard.

**Why this priority**: Modals are used for nearly every action beyond browsing; if mouse interaction stops working inside modals, the experience feels broken and inconsistent.

**Independent Test**: Can be fully tested by opening representative modals (selection list, scrollable help/details, confirmation prompt), clicking options or buttons, scrolling modal content, and dismissing the modal while confirming background panes never receive leaked clicks.

**Acceptance Scenarios**:

1. **Given** a modal dialog is open over the main workspace, **When** the user clicks or scrolls inside the modal, **Then** only the modal processes the event and background workspace panes remain unaffected.
2. **Given** a modal with selectable list items or scrollable content is open, **When** the user clicks a list item or scrolls the mouse wheel inside the modal, **Then** the clicked item becomes selected (or toggled, for multi-select modals) and scrollable content scrolls within bounds.
3. **Given** a non-blocking modal dialog is open, **When** the user clicks outside the modal bounds (on the backdrop), **Then** the modal is dismissed cleanly without leaking the click to underlying workspace panes; destructive confirmation or sync/push-blocking modals MUST ignore backdrop clicks and remain guarded.

---

### User Story 3 - Keyboard-First Ergonomics & Terminal Text Selection (Priority: P1)

A power user who relies on keyboard shortcuts and occasionally selects text in their terminal (such as repository names, URLs, or descriptions) to copy to the clipboard expects mouse capture never to trap them or degrade terminal usability.

**Why this priority**: Terminal users frequently reject mouse-enabled TUIs if mouse capture unexpectedly breaks text selection or interferes with keyboard workflows.

**Independent Test**: Can be fully tested by verifying keyboard-only workflows remain unchanged, terminal state is restored cleanly on exit or error, and text-selection ergonomics match the clarified behavior.

**Acceptance Scenarios**:

1. **Given** mouse support is active in the TUI, **When** the user wants to select and copy text natively in their terminal, **Then** mouse capture remains always-on during TUI sessions (with no extra toggle keybinding), relying on standard terminal modifier-drag (`Shift`/`Option`+drag), and the Help modal documents this tip clearly.
2. **Given** the application exits normally or encounters an unexpected error, **When** control returns to the shell, **Then** mouse capture is cleanly disabled so the user's terminal does not emit raw mouse escape sequences.

---

### Edge Cases

- Clicking outside any interactive region (e.g., empty padding, outer borders, or beyond the last row in a short list) MUST be a safe no-op and MUST NOT panic or clear valid selection.
- Rapid clicks, rapid wheel scrolling, or scrolling on an empty list MUST clamp cleanly to valid bounds without underflow, overflow, or visual jitter.
- Resizing the terminal window while hovering, scrolling, or interacting with a modal MUST recompute hit-test regions on the next render without acting on stale coordinates.
- Clicking while a blocking operation (such as initial sync or push-in-progress) is active MUST respect the same guardrails as keyboard input and never trigger concurrent mutations.
- Mouse events occurring on narrow/compact terminal layouts (where panes stack or collapse) MUST map accurately to the currently rendered layout rather than assuming a wide multi-pane layout.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The application MUST enable terminal mouse event capture during active TUI sessions and MUST always disable mouse capture cleanly upon exit or unexpected termination so the host terminal is never left in a corrupted state.
- **FR-002**: Single-clicking an interactive pane or item in the main workspace (Star Lists sidebar, repository table, details pane) MUST focus that pane and select the clicked item when applicable.
- **FR-003**: Mouse wheel scrolling over any scrollable pane (Star Lists, repository table, details pane, or scrollable modal) MUST scroll that pane's content smoothly within valid bounds without requiring a prior click to focus the pane.
- **FR-004**: Mouse interactions MUST update the exact same application state as equivalent keyboard actions so users can seamlessly alternate between mouse and keyboard at any moment with zero state desynchronization.
- **FR-005**: When a modal or overlay is active, mouse events MUST be scoped strictly to the active modal and MUST NEVER leak through to underlying workspace panes.
- **FR-006**: Mouse gesture scope is strictly limited to single-click selection/focus and mouse-wheel scrolling. Double-click actions, hover/press visual highlights, and drag-to-resize pane dividers are explicitly out of scope; pointer move and drag events MUST be ignored without side effects.
- **FR-007**: When a modal is open, single-clicking a selectable item in a list/picker modal MUST select it (or toggle it in multi-select modals), mouse-wheel scrolling inside a scrollable modal MUST scroll its content within bounds, and clicking outside the modal bounds (backdrop) MUST dismiss non-blocking modals while ignoring backdrop clicks on destructive confirmation or sync/push-blocking modals. Clickable modal footer action hints are out of scope.
- **FR-008**: Terminal mouse capture MUST remain always-on throughout active TUI sessions with no extra toggle keybinding; native terminal text selection relies on standard terminal modifier-drag (`Shift`/`Option`+drag), and the Help modal MUST document this mouse usage and text-selection tip.
- **FR-009**: Hit-testing and mouse-to-action mapping MUST remain pure and unit-testable without requiring a live TTY, preserving the project's testable architecture.
- **FR-010**: Mouse interactions MUST respect all existing safety guardrails (e.g., blocking mutations during sync/push, requiring explicit confirmation before pushing reordered lists).

### Key Entities

- **Layout Hit Regions**: The set of rendered screen rectangles for interactive workspace panes, list rows, and active modal regions captured during layout so pointer coordinates map accurately to UI targets.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Users can navigate Star Lists, select repositories, scroll all scrollable panes, and operate modals using only the mouse without needing to consult the help modal for keyboard shortcuts.
- **SC-002**: Users can alternate between mouse clicks/scrolls and keyboard shortcuts on consecutive actions with 100% state consistency (no lost focus, no stale selection, no blocked keybindings).
- **SC-003**: 100% of out-of-bounds clicks, empty-list scrolls, and narrow-terminal mouse events are handled safely with zero panics or unintended mutations.
- **SC-004**: Exiting the TUI (normally or via error/panic) restores terminal mouse state 100% of the time with zero stray escape sequences printed to the shell.
- **SC-005**: All mouse hit-testing and state transition behaviors are verified by deterministic automated tests without requiring a live terminal.

## Assumptions

- Mouse support is enabled by default on startup so modern users get immediate mouse interactivity without extra configuration.
- Existing `ThemePalette` semantic hover/press tokens remain unused for this feature since hover/press visual feedback is explicitly out of scope.
- Keyboard shortcuts remain the primary, uncompromised workflow; no existing keybindings will be removed or degraded to accommodate mouse support.

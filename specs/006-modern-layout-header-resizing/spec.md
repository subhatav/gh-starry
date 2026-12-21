# Feature Specification: Modern Layout Overhaul, Top Status Header, and Responsive Resizing

**Feature Branch**: `006-modern-layout-header-resizing`  
**Created**: 2026-12-21  
**Status**: Draft  
**Input**: User description: "Modern Layout Overhaul, Top Status Header, and Responsive Resizing — Modernize the overall TUI look and feel with balanced top/bottom space, clean visual hierarchy, and rounded borders; add a Top Header Bar with app title + @username (left), live status/sync/toast messages (center), and Rate Limit (right, gracefully abbreviated on narrow terminals) while removing status and rate-limit from the bottom bar; increase default left sidebar width (~30% with min/max bounds); split the left sidebar vertically into a compact top box for built-in Views (All Stars, Uncategorized) and a bottom box for user GitHub Lists; adapt gracefully to terminal resizes with a centered 'Terminal too small' message below minimum usable size (<60x16); add '[' and ']' keyboard shortcuts to interactively resize the left/right pane split width; fix long repository descriptions being cut off in the bottom detail pane via 2-3 line word-wrapping and add a Repo Detail modal (Enter or i) showing full unwrapped description, all topics, language, stars, list memberships, and URL."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Top Header Bar & Modernized Visual Hierarchy (Priority: P1)

As a `gh-starry` user, I want a dedicated Top Header Bar above the main panes showing the application title and active `@username` on the left, live status/sync/toast notifications in the center, and my GitHub API rate-limit budget on the right—with rounded borders and a decluttered bottom bar—so that the workspace feels balanced, modern, and scannable at a glance without cramming status information into the bottom edge.

**Why this priority**: The Top Header Bar and modernized chrome are the foundational visual frame for every screen and directly eliminate the bottom-bar crowding and rate-limit clipping users experience today.

**Independent Test**: Launch the application at standard (120x36) and narrow (70x22) terminal widths; trigger a status/toast message (e.g., sync or list action); verify the Top Header Bar renders all three zones without overlap or clipping, rounded borders frame all panes, and the bottom bar no longer displays status messages or rate-limit counters.

**Acceptance Scenarios**:

1. **Given** an authenticated user viewing the main workspace at a standard width (e.g., 120 columns), **When** the screen renders, **Then** a Top Header Bar appears above the main panes with the app title and `@username` left-aligned, any active status/sync/toast message centered, and the API rate limit right-aligned.
2. **Given** a narrow terminal width (e.g., 65–80 columns) that is still above the minimum usable size, **When** the Top Header Bar renders, **Then** the rate-limit indicator gracefully abbreviates (e.g., compact numeric format) and center status text truncates cleanly so the rate limit never overflows or disappears off the right edge.
3. **Given** the main workspace is displayed, **When** inspecting the bottom bar, **Then** it displays only contextual keybinding hints (and active filter/search prompt when in search mode) with no status/toast text and no rate-limit indicator.
4. **Given** any main pane or modal dialog is displayed, **When** the screen renders, **Then** all framed panes and modals use rounded borders with a consistent, clear active-focus visual highlight.

---

### User Story 2 - Split Left Sidebar (Views & Lists) with Balanced Default Width (Priority: P1)

As a `gh-starry` user, I want the left sidebar to default to a comfortable ~30% of the terminal width (clamped to sensible minimum and maximum bounds) and be split vertically into two stacked panes—a compact top box for built-in Views (`All Stars`, `Uncategorized`) and a scrollable bottom box for my GitHub `Lists`—so that built-in filters stay visually distinct from custom lists and list names have enough room to read without truncation.

**Why this priority**: Separating built-in Views from user-created Lists and widening the sidebar fixes the core navigation ergonomics and reclaims wasted horizontal space from the right pane.

**Independent Test**: Open the application with 10+ Star Lists; verify the left sidebar occupies ~30% of terminal width (within min/max bounds), the top box shows `All Stars` and `Uncategorized` with counts, the bottom box shows user `Lists` with counts, and vertical keyboard navigation (`j`/`k`/arrows) moves seamlessly across Views and Lists with clear focus styling.

**Acceptance Scenarios**:

1. **Given** a terminal of 120 columns width, **When** the main workspace renders at default split, **Then** the left sidebar occupies approximately 30% of the width (clamped to sensible minimum and maximum column bounds on very narrow or ultra-wide terminals).
2. **Given** the left sidebar is visible, **When** the user inspects it, **Then** it is split vertically into a compact top box titled `Views` containing `All Stars` and `Uncategorized` (with item counts) and a bottom box titled `Lists` containing the user's GitHub Star Lists (with item counts).
3. **Given** focus is on the left sidebar, **When** the user presses down (`j` / `Down`) from `Uncategorized` (the last built-in view), **Then** selection moves smoothly to the first user list in the `Lists` box (and pressing up from the first user list returns to `Uncategorized`), with the active box clearly highlighted.
4. **Given** the user has zero custom Star Lists, **When** the `Lists` box renders, **Then** it displays a clear empty-state hint (e.g., how to create a list) without breaking navigation in the `Views` box.

---

### User Story 3 - Wrapped Repository Descriptions & Repo Detail Modal (Priority: P2)

As a `gh-starry` user, I want long repository descriptions in the bottom detail pane to wrap cleanly across 2–3 lines instead of cutting off mid-sentence, and I want to press `Enter` or `i` on any selected repository to open a Repo Detail modal showing the full unwrapped description, all topics, primary language, star count, list memberships, and repository URL, so that I can evaluate starred repositories without leaving the terminal.

**Why this priority**: Repository descriptions and metadata are essential for deciding which Star Lists a repository belongs in; truncated one-line descriptions force users to open a browser just to read what a repo does.

**Independent Test**: Select a repository with a 250+ character description and multiple topics/lists; verify the bottom detail pane wraps the description across 2–3 lines without mid-word clipping; press `Enter` (and separately `i`) to open the Repo Detail modal; verify all metadata fields render completely and `Esc`/`q` closes the modal cleanly.

**Acceptance Scenarios**:

1. **Given** a selected repository with a long description (e.g., 200+ characters), **When** the bottom detail pane renders, **Then** the description word-wraps cleanly across 2–3 lines, appending an ellipsis only if it exceeds the available wrapped lines.
2. **Given** focus is on the repository list and a repository is selected, **When** the user presses `Enter` or `i`, **Then** a centered Repo Detail modal opens displaying the repository's full name, complete word-wrapped description, all topics, primary language, star count, current Star List memberships, and full URL.
3. **Given** the Repo Detail modal is open for a repository with a very long description or many topics, **When** the content exceeds the modal height, **Then** the user can scroll the modal body (`j`/`k` or `Up`/`Down`) and close it with `Esc`, `q`, `Enter`, or `i`.
4. **Given** the Repo Detail modal is open, **When** the user closes it, **Then** focus and selection return to the exact same repository in the repository pane.

---

### User Story 4 - Interactive Pane Resizing & Graceful Small-Terminal Handling (Priority: P2)

As a `gh-starry` user, I want to press `[` and `]` to interactively shrink or widen the left sidebar split, and I want the interface to adapt gracefully when I resize my terminal window—showing a clean centered "Terminal too small" message whenever the terminal shrinks below a usable minimum size (60x16)—so that the layout never breaks, overlaps, or panics at any window size.

**Why this priority**: Developers frequently run TUIs inside tmux splits, IDE terminals, and tiling window managers where window dimensions change dynamically.

**Independent Test**: Press `[` and `]` repeatedly and verify the sidebar width steps smoothly and clamps at its minimum and maximum bounds; resize the terminal below 60 columns wide or 16 rows tall and verify a centered "Terminal too small" message appears showing current vs. required dimensions; resize back above 60x16 and verify the full workspace restores intact with the user's chosen split ratio preserved.

**Acceptance Scenarios**:

1. **Given** the main workspace is active (no modal or text input open), **When** the user presses `[` or `]`, **Then** the left sidebar width decreases or increases by a fixed step (e.g., 2–3 percentage points), immediately re-rendering both panes within the allowed min/max bounds.
2. **Given** the user has already reached the minimum or maximum sidebar width bound, **When** the user presses `[` (at min) or `]` (at max), **Then** the split width stays clamped at the bound with no error or visual glitch.
3. **Given** the terminal is resized to fewer than 60 columns wide or fewer than 16 rows tall, **When** the screen renders, **Then** the normal panes are replaced by a clean centered "Terminal too small" message indicating the current size and minimum required size (`60x16`), and the application remains responsive to `q` (quit) and subsequent resize events.
4. **Given** the terminal was below `60x16` and is resized back to at least `60x16`, **When** the next frame renders, **Then** the full workspace restores automatically with all application state, selections, and the user's custom split width preserved.

---

### Edge Cases

- **Unauthenticated / Onboarding state**: When no `@username` is loaded yet (e.g., during initial sync or onboarding), the Top Header Bar displays the app title without a broken `@` placeholder, and omits or shows a neutral placeholder for rate limit until the first API response arrives.
- **Simultaneous long toast and narrow terminal**: When a long status/toast message is active at width 60–75, the Top Header Bar prioritizes keeping the app title (left) and abbreviated rate limit (right) visible while truncating the center message with an ellipsis.
- **Zero repositories in current view**: Pressing `Enter` or `i` when the repository pane is empty does nothing (does not open an empty Repo Detail modal or panic).
- **Repository with missing optional metadata**: When a repository has no description, no topics, no primary language, or belongs to no Star Lists, the Repo Detail modal displays clean fallback labels (e.g., `No description`, `None`) without blank gaps or panics.
- **Keybinding conflicts**: `[` and `]` only resize panes when in normal navigation mode (not when typing in search/filter, list creation/rename, token input, or other text-entry modals). `Enter` continues to confirm modals when a modal is open, and opens the Repo Detail modal only when in normal navigation mode on the repository pane.
- **Extreme terminal dimensions**: At `0x0` or very tiny sizes (e.g., `10x3`), the "Terminal too small" fallback renders safely without panicking or overflowing bounds.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The application MUST render a Top Header Bar above the main panes with three aligned zones: application title and active `@username` on the left, live status/sync/toast messages in the center, and GitHub API rate-limit budget on the right.
- **FR-002**: The Top Header Bar MUST gracefully abbreviate the rate-limit display on narrow terminals and truncate center status text as needed so that the rate limit never overflows or clips off-screen at any usable terminal width (>= 60 columns).
- **FR-003**: The bottom bar MUST no longer display status/toast messages or rate-limit counters; it MUST be reserved for contextual keybinding hints (and active search/filter input when applicable).
- **FR-004**: All main panes and modal dialogs MUST use rounded borders and a consistent visual hierarchy that clearly distinguishes the currently focused pane from unfocused panes.
- **FR-005**: The left sidebar MUST default to approximately 30% of the terminal width, clamped to sensible minimum and maximum bounds so it remains readable on narrow terminals and does not waste space on ultra-wide terminals.
- **FR-006**: The left sidebar MUST be split vertically into two stacked panes: a compact top box for built-in Views (`All Stars`, `Uncategorized`) and a bottom box for user GitHub `Lists`, each displaying item counts.
- **FR-007**: Vertical navigation within the left sidebar MUST allow seamless movement between the built-in `Views` box and the user `Lists` box without requiring a separate pane-switch shortcut.
- **FR-008**: Users MUST be able to interactively adjust the left/right pane split width in normal mode using `[` (shrink left sidebar) and `]` (widen left sidebar), clamped within the configured minimum and maximum bounds.
- **FR-009**: When the terminal dimensions fall below the minimum usable threshold (60 columns wide by 16 rows tall), the application MUST replace the normal layout with a centered "Terminal too small" message showing current and minimum dimensions, while remaining responsive to resize and quit events.
- **FR-010**: The bottom repository detail pane MUST word-wrap long repository descriptions across 2–3 lines instead of truncating after a single line.
- **FR-011**: Pressing `Enter` or `i` while a repository is selected in normal mode MUST open a Repo Detail modal displaying the repository's full name, complete unwrapped (word-wrapped) description, all topics, primary language, star count, Star List memberships, and URL.
- **FR-012**: The Repo Detail modal MUST support vertical scrolling when content exceeds the modal height and MUST close cleanly via `Esc`, `q`, `Enter`, or `i`, returning focus to the previously selected repository.
- **FR-013**: All layout state changes (sidebar split width, Repo Detail modal open/close/scroll, focus state) MUST follow pure state transitions with zero I/O or panics, and MUST NOT introduce unnecessary persistent local storage or new third-party dependencies unless strictly justified.

### Key Entities

- **Layout Split State**: Represents the user's current left-sidebar width percentage (default ~30%, bounded by min/max limits) and responsive terminal size threshold state.
- **Sidebar Section**: Logical grouping of the left sidebar into two stacked visual boxes—Built-in `Views` (`All Stars`, `Uncategorized`) and User `Lists`—sharing unified vertical selection.
- **Repo Detail View State**: Represents the open/closed state and vertical scroll offset for the Repo Detail modal inspecting the currently selected repository.

## Assumptions

- **Minimum terminal size**: `60` columns wide by `16` rows tall is the minimum usable viewport; below either dimension, the "Terminal too small" screen is shown.
- **Sidebar width bounds**: Default `30%`, interactive resize step `2%` (or `3%`), clamped between `20%` (min ~18–20 cols) and `45%` (max ~45–50 cols) so both sidebar and repo list remain usable.
- **No persistence of split width**: Consistent with the project's Lean Footprint & Single Source of Truth principle (no local config/state files), the custom split width adjusted via `[` / `]` lives in memory for the current session only.
- **Existing keybindings**: `Enter` on the left sidebar continues to select/focus the repository pane (or open Repo Detail only when focus is on the repository pane); `i` opens Repo Detail for the currently selected repository from either main pane when a repository is available.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: At every terminal width from 60 to 240 columns, the Top Header Bar displays the app title, `@username` (when authenticated), and rate limit with 0% horizontal clipping or overflow.
- **SC-002**: Users can read at least 2–3 full lines of repository descriptions directly in the bottom detail pane without opening a modal, and can view 100% of any repository's description, topics, and metadata in 1 keypress (`Enter` or `i`).
- **SC-003**: Resizing the terminal to any dimension down to `0x0` and back to `>=60x16` produces zero visual corruption, zero overlapping borders, and zero crashes/panics.
- **SC-004**: Users can adjust the sidebar split width via `[` and `]` across the full allowed range in under 2 seconds with immediate visual feedback.
- **SC-005**: All existing and new automated unit tests, formatting checks, strict lints, and unused-dependency checks pass with zero warnings.

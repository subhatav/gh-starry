# Feature Specification: UI Alignment Fixes, Resize Clamping, Sync Loader Deduplication, and Redesigned Repo Detail Modal

**Feature Branch**: `fix/ui-polish-and-detail-modal`

**Created**: 2026-12-21

**Status**: Draft

**Input**: User description: "UI Alignment Fixes, Resize Clamping, Sync Loader Deduplication, and Redesigned Repo Detail Modal: (1) Fix ] / [ resize clamping bug so stored split state is clamped to exact visual min/max bounds for the current terminal width; (2) Fix Views/Lists sidebar alignment with fixed-width leading gutter so text never jumps on focus change, and ensure smooth discoverable switching between Views and Lists; (3) Deduplicate startup sync loading text so initial boot shows centered animated spinner + detailed progress in the main right pane while top bar stays clean, and background refreshes use top header spinner only; (4) Compact bottom detail bar with single-line ... truncation, plus redesigned modern Repo Detail modal (Enter / i) with styled metadata badges, full wrapped description with vertical scrolling, and interactive keyboard resizing."

## Clarifications

### Session 2026-12-21

- Q: Which keyboard shortcuts should resize the Repo Detail modal? → A: Proportional steps with `+` / `-` (`=` as alias for `+`) and `0` to reset to default, remembered for the current session.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Immediate Split-Pane Resize Response at Bounds (Priority: P1)

As a terminal user adjusting the sidebar width with `]` (widen) and `[` (narrow), I want the split boundary to respond immediately on the very first keypress when I reverse direction, even if I previously pressed `]` or `[` repeatedly past the visual limit.

**Why this priority**: Currently, pressing `]` past the visual maximum silently accumulates out-of-bounds state, making `[` appear broken for several keypresses. This is a direct usability bug in core layout navigation.

**Independent Test**: Open the TUI at any supported terminal width, press `]` ten times until the sidebar reaches its maximum visual width, then press `[` once and verify the sidebar visibly narrows on that first keypress. Repeat in reverse (`[` ten times, then `]` once) and verify immediate widening.

**Acceptance Scenarios**:

1. **Given** the sidebar is at its maximum visual width for the current terminal width, **When** the user presses `]` five additional times and then presses `[` once, **Then** the sidebar immediately narrows by one step on the first `[` keypress.
2. **Given** the sidebar is at its minimum visual width for the current terminal width, **When** the user presses `[` five additional times and then presses `]` once, **Then** the sidebar immediately widens by one step on the first `]` keypress.
3. **Given** the user resizes the terminal window to a narrower or wider width, **When** the user next presses `[` or `]`, **Then** the resize step starts from the effective clamped visual width for the new terminal size rather than an out-of-bounds stored value.

---

### User Story 2 - Stable Sidebar Alignment and Smooth Views/Lists Switching (Priority: P1)

As a user navigating between the Views pane, Lists pane, and Repositories pane, I want every row in the Views and Lists panes to stay horizontally aligned regardless of which pane has focus, and I want switching between Views and Lists to feel seamless and discoverable.

**Why this priority**: Visual jitter when focus moves between panes degrades polish and readability, while clear Views/Lists switching is used constantly during repository browsing and organization.

**Independent Test**: Move focus between Views, Lists, and Repositories using `Up`/`Down`, `Tab`/`Shift+Tab`, and pane-focus shortcuts; verify that no row label in Views or Lists shifts horizontally when focus enters or leaves either pane.

**Acceptance Scenarios**:

1. **Given** focus is on the Views pane with an item selected, **When** focus moves to the Lists pane or the Repositories pane, **Then** all item labels in the Views pane remain at the exact same horizontal column (a fixed-width leading gutter is reserved on every row whether selected or unselected).
2. **Given** focus is on the Lists pane with a list selected, **When** focus moves to the Views pane or the Repositories pane, **Then** all item labels in the Lists pane remain at the exact same horizontal column.
3. **Given** focus is on the last item in the Views pane, **When** the user presses `Down` (or `j`), **Then** focus transitions smoothly to the first item in the Lists pane without losing selection context; pressing `Up` (or `k`) from the first item in Lists transitions smoothly back to the last item in Views.
4. **Given** focus is in any main pane (Views, Lists, or Repositories), **When** the user presses `Tab` or `Shift+Tab`, **Then** focus cycles predictably through the panes with clear active-pane visual distinction.

---

### User Story 3 - Deduplicated Startup and Background Sync Indicators (Priority: P2)

As a user launching `gh-starry` or triggering a refresh, I want sync progress to appear in exactly one appropriate place at a time—centered in the main repository area during initial startup, and compactly in the top header bar during background refreshes.

**Why this priority**: Showing sync status simultaneously in both the top header and the main pane creates visual clutter and looks unpolished on first launch.

**Independent Test**: Launch the TUI against an account with starred repositories and observe that only the centered main-pane loader displays during initial boot (top header shows no sync text/spinner). After initial sync finishes, trigger a manual refresh (`r`) and observe that the top header displays the spinner/progress while the main pane continues showing the repository list.

**Acceptance Scenarios**:

1. **Given** the application has just started and initial sync has not yet completed, **When** sync is in progress, **Then** the main repository pane displays the centered animated spinner and detailed sync progress, and the top header bar displays no sync spinner or sync progress text.
2. **Given** initial sync has completed at least once and repositories are rendered, **When** a background refresh is triggered, **Then** the top header bar displays the compact animated spinner and refresh status while the main repository pane continues rendering the repository list without replacing it with a full-pane loader.
3. **Given** initial sync completes with zero starred repositories, **When** the empty state is shown, **Then** neither the top header nor the main pane displays a stuck sync spinner.

---

### User Story 4 - Compact Bottom Detail Bar and Redesigned Resizable Repo Detail Modal (Priority: P2)

As a user browsing starred repositories, I want the bottom detail bar to stay compact on a single line with clean `...` truncation, and I want the Repo Detail modal (`Enter` / `i`) to present a polished, modern layout with styled metadata badges, a scrollable wrapped description, and interactive keyboard resizing.

**Why this priority**: Multi-line wrapping in the bottom bar wastes vertical space needed for scanning repositories, while an upgraded, resizable Repo Detail modal gives users a comfortable deep-dive view for long descriptions and rich metadata.

**Independent Test**: Select a repository with a long description and many topics. Verify the bottom detail bar stays compact with single-line `...` truncation. Press `Enter` (or `i`) to open the Repo Detail modal, verify styled metadata badges (stars, language, topics, Star List memberships), scroll a long wrapped description vertically, and resize the modal interactively via keyboard shortcuts.

**Acceptance Scenarios**:

1. **Given** a selected repository has a description longer than the available bottom detail bar width, **When** the main screen is rendered, **Then** the description in the bottom detail bar is truncated cleanly to a single line ending with `...` without wrapping onto additional lines.
2. **Given** a repository is selected in the Repositories pane, **When** the user presses `Enter` or `i`, **Then** the redesigned Repo Detail modal opens with clear visual hierarchy: repository title/header, styled metadata badges (star count, primary language, topics, and Star List memberships), and a cleanly wrapped description body.
3. **Given** the Repo Detail modal is open for a repository whose description and metadata exceed the modal viewport height, **When** the user presses vertical scroll keys (`Up`/`Down`, `j`/`k`, `PgUp`/`PgDn`), **Then** the modal content scrolls smoothly within bounds and shows a scroll indicator when more content exists above or below.
4. **Given** the Repo Detail modal is open, **When** the user presses `+` (or `=`) to enlarge, `-` to shrink, or `0` to reset to the default size, **Then** the modal resizes proportionally in discrete steps within safe minimum and maximum bounds relative to the current terminal size, re-wrapping the description, clamping the scroll offset as needed, and remembering the chosen size for the remainder of the session.
5. **Given** the Repo Detail modal is open, **When** the user presses `Esc`, `q`, `Enter`, or `i`, **Then** the modal closes cleanly and returns focus to the Repositories pane.

---

### Edge Cases

- **Very narrow or short terminals**: Both the main split-pane clamping and the Repo Detail modal dimensions MUST clamp safely so borders, headers, and footers never panic, overlap, or render zero-width/zero-height content.
- **Repositories with missing optional metadata**: Repositories with no description, no primary language, zero topics, or zero Star List memberships MUST render cleanly in both the bottom detail bar and the Repo Detail modal without empty badge artifacts.
- **Unicode and wide characters**: Truncation with `...` in the bottom detail bar and wrapping in the Repo Detail modal MUST handle multi-byte UTF-8 characters and emojis safely without splitting characters or panicking.
- **Empty Lists pane**: When the user has zero custom Star Lists, navigating `Down` from the last Views item MUST not crash or trap focus; alignment in Views remains stable.
- **Sync error during initial boot**: If initial sync fails before any repositories are loaded, the main pane loader MUST clear cleanly and surface the error state without leaving a stuck spinner in either the header or the main pane.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Split-pane resize controls (`[` and `]`) MUST clamp the stored split size directly to the exact effective minimum and maximum visual bounds for the current terminal width so reversing direction always takes effect on the first keypress.
- **FR-002**: Terminal resize events MUST keep the effective split size within the valid visual bounds for the new terminal dimensions so subsequent `[` / `]` keypresses never lag behind an out-of-bounds stored value.
- **FR-003**: Every row in both the Views pane and the Lists pane MUST reserve a fixed-width 2-character leading gutter (`▸ ` when selected/active, `  ` otherwise) so item text never shifts horizontally when focus moves between panes.
- **FR-004**: Keyboard navigation between Views and Lists MUST preserve seamless `Up`/`Down` (and `j`/`k`) boundary traversal and predictable `Tab`/`Shift+Tab` pane focus cycling with clear active-pane styling.
- **FR-005**: During initial startup sync (when the application has not yet completed its first sync), sync progress and animated spinner MUST render only inside the main repository pane; the top header bar MUST NOT display duplicate sync text or spinner.
- **FR-006**: During subsequent background refreshes (after initial sync has completed at least once), sync progress and animated spinner MUST render only in the top header bar while the main repository pane continues displaying the repository list.
- **FR-007**: The bottom repository detail bar MUST truncate overflowing text on a single line with `...` (Unicode-safe) rather than wrapping onto multiple lines.
- **FR-008**: The Repo Detail modal (`Enter` / `i`) MUST display a structured modern layout with clear visual hierarchy, styled metadata badges for stars, primary language, topics, and Star List memberships, and a full word-wrapped description.
- **FR-009**: The Repo Detail modal MUST support vertical scrolling (`Up`/`Down`, `j`/`k`, `PgUp`/`PgDn`) with clamped scroll bounds and a visible scroll position/overflow cue when content exceeds the modal viewport.
- **FR-010**: The Repo Detail modal MUST support interactive proportional keyboard resizing via `+` (with `=` as alias) to enlarge, `-` to shrink, and `0` to reset to default size, clamped within safe minimum and maximum bounds relative to the terminal size, dynamically re-wrapping content, clamping scroll position, and remembering the chosen size for the current session.
- **FR-011**: All new and modified UI state transitions MUST remain pure, deterministic, panic-free, and unit-testable without requiring a live terminal or network connection.

### Key Entities

- **Split Layout State**: Represents the user's preferred sidebar width/percentage, constrained to the effective visual min/max bounds for the active terminal width.
- **Sync Lifecycle State**: Tracks whether initial sync has completed at least once (`has_synced_once`) and whether a sync is currently active, governing where the sync indicator is displayed.
- **Repo Detail Modal State**: Tracks the currently inspected repository, vertical scroll offset, and session-persisted proportional modal size (clamped to terminal bounds, resettable with `0`).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Pressing `]` any number of times past the visual maximum followed by a single `[` keypress visibly narrows the sidebar on the 1st keypress (100% immediate response in both directions across all supported terminal widths).
- **SC-002**: Zero horizontal text displacement (0 columns of shift) occurs on any Views or Lists row when moving focus between Views, Lists, and Repositories panes.
- **SC-003**: At every point during initial startup sync and background refresh, sync progress appears in at most 1 UI region (never simultaneously in both header and main pane).
- **SC-004**: The bottom detail bar never wraps overflowing descriptions onto extra lines, preserving consistent vertical height for the repository list.
- **SC-005**: Users can open the Repo Detail modal, read all metadata badges and wrapped description lines via vertical scrolling, and resize the modal interactively with immediate visual feedback and zero rendering panics across terminal sizes from 80x24 upward.

## Assumptions

- Existing keybindings for split-pane resizing (`[` and `]`), pane focus (`Tab`/`Shift+Tab`, `Up`/`Down`, `j`/`k`), refresh (`r`), and opening the Repo Detail modal (`Enter` / `i`) remain unchanged.
- No new external crate dependencies are required; all layout, badge styling, truncation, scrolling, and modal resizing are achievable with the existing `ratatui` + `crossterm` stack.
- Modal resize uses `+` / `-` (`=` as alias for `+`) for proportional steps and `0` to reset to default, with the chosen size remembered in memory for the current session (not persisted to disk, per Constitution Principle II).

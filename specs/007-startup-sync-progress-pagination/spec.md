# Feature Specification: Engaging Startup Sync Progress and Dynamic Pane Pagination

**Feature Branch**: `feat/startup-sync-progress-pagination`  
**Created**: 2026-12-21  
**Status**: Draft  
**Input**: User description: "Engaging Startup Sync Progress and Dynamic Pane Pagination: Render the TUI immediately on launch (never leave the user on a blank or frozen terminal while syncing). During initial sync and manual refresh, show an animated spinner and live progress counts (e.g. 'Syncing Star Lists... 4/12 | Starred repos: 140 loaded') in the UI so the app feels responsive and alive. Implement dynamic pagination for both the Lists pane and Repos pane calculated from each pane's actual visible row height and total item count. Display a clean page/position indicator (e.g. 'Page 1/4 · 1-25 of 92') in the pane border, recalculate dynamically on terminal resize, and support page-jump navigation (PgUp / PgDn)."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Immediate Launch with Live Sync Progress (Priority: P1)

When a user launches `gh-starry` or triggers a manual refresh, the terminal interface appears immediately—never leaving the user staring at a blank or frozen terminal—and displays a continuously animating spinner alongside live progress counts as Star Lists and starred repositories are fetched.

**Why this priority**: First impressions and perceived responsiveness are critical. Users with hundreds or thousands of starred repositories currently experience a silent wait before seeing their data; immediate rendering with live progress makes the application feel alive and trustworthy.

**Independent Test**: Launch the application against a live or simulated multi-page sync, verify the full layout renders immediately before any remote data arrives, observe the spinner animating and progress counts incrementing as pages arrive, and verify the user can quit cleanly even while sync is in progress.

**Acceptance Scenarios**:

1. **Given** a user launches `gh-starry` with valid credentials, **When** the application starts, **Then** the TUI shell (top header, sidebar, repositories pane, and bottom detail/footer bar) renders immediately without waiting for the initial sync to finish.
2. **Given** an initial sync is in progress, **When** Star Lists and starred repositories are being fetched in pages, **Then** the UI displays an animated spinner and live progress text showing the current sync phase and counts (e.g., `Syncing Star Lists... 4/12 | Starred repos: 140 loaded`), updating smoothly as each page completes.
3. **Given** an initial sync is in progress and no repositories have loaded yet, **When** the user views the repositories pane, **Then** a clear loading state with the animated spinner and current progress summary is shown instead of a misleading "no repositories" empty state.
4. **Given** the user has already loaded data and triggers a manual refresh, **When** the refresh runs, **Then** the existing lists and repositories remain visible while the top header displays the animated spinner and live refresh progress counts until the updated data replaces the view.
5. **Given** an initial sync or manual refresh is in progress, **When** the user presses the quit key (`q` or `Ctrl+C`), **Then** the application exits cleanly and restores the terminal without waiting for the network request to time out.

---

### User Story 2 - Dynamic Pagination & Border Indicators for Lists and Repos Panes (Priority: P2)

When browsing large collections of Star Lists or starred repositories, both the Lists pane and the Repos pane dynamically calculate pagination from each pane's actual visible row height and total item count, displaying a clean page and item-range indicator in the pane border that updates automatically on navigation and terminal resize.

**Why this priority**: Users managing dozens of Star Lists and hundreds of starred repositories need immediate spatial awareness of where they are in a list and how many items remain, without relying on fixed, arbitrary page sizes that break when the terminal is resized.

**Independent Test**: Populate the Lists pane and Repos pane with more items than fit in the visible viewport, verify the pane borders display accurate page and item-range indicators (e.g., `Page 1/4 · 1-25 of 92`), resize the terminal taller and shorter, and verify the page count, current page, and visible range recalculate immediately without panics or off-by-one errors.

**Acceptance Scenarios**:

1. **Given** the Repos pane has 92 repositories and its visible inner height fits 25 rows, **When** the user is viewing the first 25 repositories, **Then** the Repos pane border displays a clean indicator such as `Page 1/4 · 1-25 of 92`.
2. **Given** the Lists pane has 18 Star Lists and its visible inner height fits 10 rows, **When** the user navigates down into the second page of Star Lists, **Then** the Lists pane border updates to reflect the current page and visible item range (e.g., `Page 2/2 · 11-18 of 18`).
3. **Given** either pane is displaying paginated items, **When** the user resizes the terminal window (making it taller or shorter), **Then** the page size, total pages, current page, and visible item range recalculate immediately based on the new visible row height, keeping the currently selected item visible.
4. **Given** a pane contains fewer items than or equal to its visible row height (fits on a single page), **When** the pane renders, **Then** the border displays a concise, accurate indicator without redundant multi-page clutter (e.g., `1-8 of 8`, or omitted when 0 items).
5. **Given** a filter or search query narrows the Repos pane from 92 repositories to 12, **When** the filter is applied, **Then** pagination recalculates against the filtered count (`12`), clamping the selection and page index cleanly.

---

### User Story 3 - Page-Jump Navigation (`PgUp` / `PgDn`) (Priority: P3)

Users can rapidly jump forward and backward by a full visible page in whichever pane is currently focused (Lists or Repos) using `PgUp` and `PgDn`, without having to hold down `j`/`k` or arrow keys.

**Why this priority**: Keyboard-driven power users with large star collections need fast vertical traversal that matches the exact visible page size of the focused pane.

**Independent Test**: Focus the Repos pane with 92 items and 25 visible rows, press `PgDn` repeatedly until reaching the last page, press `PgUp` back to page 1, then repeat in the Lists pane; verify selection moves by one visible page per keypress and clamps cleanly at the first and last items.

**Acceptance Scenarios**:

1. **Given** the Repos pane is focused with 92 items and 25 visible rows and item 1 is selected, **When** the user presses `PgDn`, **Then** the selection advances by one visible page (to item 26, Page 2/4) and the viewport updates to show Page 2.
2. **Given** the Repos pane is focused on Page 2, **When** the user presses `PgUp`, **Then** the selection moves back by one visible page (to Page 1) and the viewport updates to show Page 1.
3. **Given** the user is on the last page of either pane, **When** the user presses `PgDn`, **Then** the selection clamps cleanly to the last item without wrapping unexpectedly or panicking.
4. **Given** the user is on the first page of either pane, **When** the user presses `PgUp`, **Then** the selection clamps cleanly to the first item without panicking.
5. **Given** the Lists pane is focused (including when a built-in View is selected), **When** the user presses `PgDn` or `PgUp`, **Then** navigation advances or retreats smoothly across the sidebar items by one visible Lists-pane page, clamping at the top (`All Stars`) and bottom (last Star List).

---

### Edge Cases

- **Zero items in a pane**: When a Star List or filter yields 0 repositories (or the user has 0 Star Lists), pagination MUST NOT divide by zero; the border indicator omits the page/range string (or shows `0`) and `PgUp`/`PgDn` are safe no-ops.
- **Very small terminal height (just above the minimum `60x16` guard)**: When a pane's inner row height shrinks to 1–3 rows, page size MUST clamp to at least 1 row so pagination math never divides by zero or panics.
- **Narrow pane width**: When a pane's border width is too narrow to fit both the pane title and the full `Page X/Y · A-B of N` indicator, the indicator MUST gracefully abbreviate (e.g., `P1/4` or `1/4`) or truncate without corrupting the border layout.
- **Sync failure during startup**: If the initial sync fails (e.g., network error or rate-limit exhaustion), the spinner stops immediately, the error is surfaced clearly in the header/status area, and the user can retry with manual refresh or quit cleanly.
- **Fast sync (sub-100ms)**: If sync completes very quickly, the UI transitions cleanly from the loading state to the populated state without visual flicker or stuck spinner frames.
- **Modal open during sync or `PgUp`/`PgDn`**: While a modal (help, create list, repo detail, confirm push, etc.) is open, `PgUp`/`PgDn` MUST NOT move background pane selections; the header spinner may continue animating cleanly until sync completes.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The application MUST initialize and render the TUI immediately on startup before the initial remote sync completes, rather than blocking terminal rendering on network I/O.
- **FR-002**: During both initial startup sync and manual refresh, the UI MUST display an animated spinner that advances continuously at a smooth visual cadence (e.g., ~8–12 frames per second) until the sync finishes or fails.
- **FR-003**: During initial startup sync and manual refresh, the sync workflow MUST emit incremental progress updates as pages of Star Lists and starred repositories are fetched, including counts of loaded items and known totals where available (e.g., `Syncing Star Lists... 4/12 | Starred repos: 140 loaded`).
- **FR-004**: During initial startup sync (before the first successful sync completes), the Repos pane MUST display a dedicated loading state showing the animated spinner and live progress text rather than an empty-list message.
- **FR-005**: During a manual refresh after data has already loaded, the UI MUST keep the currently loaded lists and repositories visible while displaying the animated spinner and live progress text in the top header bar.
- **FR-006**: The user MUST be able to quit the application (`q` or `Ctrl+C`) immediately while an initial sync or manual refresh is in progress.
- **FR-007**: Both the Lists pane and the Repos pane MUST compute pagination dynamically from each pane's actual visible inner row height (`page_size = visible_rows.max(1)`) and current total item count.
- **FR-008**: Each paginated pane MUST display a clean page and visible-range indicator in its border (e.g., `Page 1/4 · 1-25 of 92` when spanning multiple pages; concise `1-8 of 8` when all items fit on one page; omitted when empty), with graceful abbreviation if the border width is narrow.
- **FR-009**: Whenever the terminal is resized, or whenever the item count changes (due to sync, filtering, list switching, or list creation/deletion), both panes MUST immediately recalculate their page size, total pages, current page, and visible item range while keeping the selected item within bounds and visible.
- **FR-010**: In normal mode, pressing `PgDn` MUST advance the selection in the currently focused pane (Lists or Repos) by one visible page, clamping to the last item; pressing `PgUp` MUST move the selection backward by one visible page, clamping to the first item.
- **FR-011**: The help modal / keybinding reference MUST document `PgUp` / `PgDn` page-jump navigation.

### Key Entities

- **SyncProgress**: Represents the live state of an active sync or refresh—including the current phase (e.g., fetching viewer/lists, fetching starred repositories), loaded counts, optional total counts, and spinner frame index.
- **PaginationInfo**: Pure computed metadata for a scrollable pane—`current_page` (1-based), `total_pages` (1-based, or 0 when empty), `page_size` (visible rows, minimum 1), `range_start` (1-based), `range_end` (1-based), and `total_items`.

## Assumptions

- The top header bar (introduced in `006-modern-layout-header-resizing`) is the primary location for the live sync spinner and progress summary during both initial sync and manual refresh, with the Repos pane also showing a centered loading state on initial startup before any data arrives.
- `PgUp` and `PgDn` operate in normal mode only (not while typing in search/filter input or while a modal is open).
- Page-based calculation uses the pane's actual visible inner row height from the current layout frame, so any future layout changes (header height, detail pane height, terminal resize) automatically keep pagination accurate.
- Single-page panes show a concise item-range indicator (e.g., `1-8 of 8`) rather than `Page 1/1 · 1-8 of 8` to keep the border clean; multi-page panes show `Page X/Y · A-B of N`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: On launch, the first rendered TUI frame appears in under 100ms regardless of how many Star Lists or starred repositories the user has on GitHub.
- **SC-002**: During any sync taking longer than 200ms, the user sees an actively animating spinner and at least one live progress count update before sync completes.
- **SC-003**: For any combination of item count (`0` to `10,000+`) and terminal size (from `60x16` up to `300x100`), both panes display mathematically exact 1-based page numbers and item ranges with zero panics, zero off-by-one errors, and zero border corruption.
- **SC-004**: Users can traverse a 200-item repository list from start to end in at most `ceil(200 / visible_rows)` keypresses using `PgDn`, and return to the top with `PgUp`.
- **SC-005**: Resizing the terminal updates the displayed page counts and visible item ranges on the very next rendered frame without losing the user's selected item.

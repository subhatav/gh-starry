# Feature Specification: Ergonomic Keybindings, Selection-Mode Ribbon, and Dynamic Modal Sizing

**Feature Branch**: `feat/ergonomic-keybindings-modals`  
**Created**: 2026-12-21  
**Status**: Draft  
**Input**: Ergonomic keybindings (Alt+Up/Alt+Down for reordering, case-insensitive single-letter shortcuts with no colliding upper/lower meanings), dynamically context-aware bottom keybinding ribbon (Views vs. Lists vs. Repos, Selection Mode, Unsaved Order state), and dynamic content-aware modal sizing with vertical scrolling across all modals.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ergonomic, Case-Insensitive Keybindings & Arrow Reordering (Priority: P1)

As a `gh-starry` user, I want single-letter shortcuts to work regardless of Caps Lock or Shift state and to reorder repositories using `Alt+Up` / `Alt+Down`, so I never trigger the wrong action or fight awkward uppercase-only bindings.

**Why this priority**: Keybindings are the primary interaction surface of a TUI. Eliminating uppercase/lowercase collisions and moving repo reordering to `Alt+Up`/`Alt+Down` immediately improves daily ergonomics and prevents accidental actions.

**Independent Test**: Can be verified by dispatching lowercase and uppercase letter key events across normal mode and modals, plus `Alt+Up` and `Alt+Down` in a Star List, and confirming every action maps deterministically without case collisions.

**Acceptance Scenarios**:

1. **Given** the user is viewing a Star List in the Repos pane, **When** they press `Alt+Up` or `Alt+Down`, **Then** the highlighted repository moves up or down one position in the staged local order.
2. **Given** Caps Lock is enabled (or Shift is held), **When** the user presses any single-letter shortcut (`j`/`J`, `k`/`K`, `h`/`H`, `l`/`L`, `m`/`M`, `n`/`N`, `d`/`D`, `p`/`P`, `u`/`U`, `a`/`A`, `e`/`E`, `o`/`O`, `i`/`I`, `q`/`Q`, etc.) in normal mode or inside non-text-input modals, **Then** the exact same action is triggered as its lowercase counterpart.
3. **Given** the user wants to refresh from GitHub or rename a Star List, **When** they press `r`/`R` anywhere in normal mode, **Then** a global Refresh/Sync is triggered; **When** they press `c`/`C` while a Star List is focused in the Lists pane, **Then** the Rename Star List modal opens.
4. **Given** the user wants to sort or reverse a Star List's order, **When** they press `s`/`S`, **Then** the Sort Picker modal opens; **When** they press `v`/`V`, **Then** the active Star List's staged order is reversed.
5. **Given** the user opens the Help modal (`?`), **When** they read the shortcut reference, **Then** every listed shortcut accurately reflects the updated ergonomic keybindings (including `Alt+Up`/`Alt+Down` and no uppercase-only basic actions).

---

### User Story 2 - Dynamically Context-Aware Bottom Keybinding Ribbon (Priority: P1)

As a `gh-starry` user, I want the bottom keybinding ribbon to dynamically reflect my current pane, active multi-selection, and unsaved list order state, so I can discover every relevant action at a glance without opening Help (`?`).

**Why this priority**: Users should never have to memorize or look up basic context-specific actions like list CRUD, batch assignment, or pushing/undoing staged order changes.

**Independent Test**: Can be verified by rendering the bottom ribbon across distinct states: Views focused, Lists focused, Repos focused (clean), Repos focused with multi-selection active, and Repos focused with an unsaved/dirty list order.

**Acceptance Scenarios**:

1. **Given** no repositories are multi-selected and the left sidebar has a Built-in View (`All Stars` or `Uncategorized`) focused, **When** the bottom ribbon renders, **Then** it displays View-appropriate hints (e.g., navigation, focus switch, filter, refresh, help) and omits Star List CRUD hints that cannot apply to Views.
2. **Given** no repositories are multi-selected and the left sidebar has a Star List focused, **When** the bottom ribbon renders, **Then** it displays List-management hints (Create `n`, Rename `c`, Delete `d`, plus navigation/focus/help).
3. **Given** no repositories are multi-selected and the Repos pane is focused on a clean (non-dirty) view or list, **When** the bottom ribbon renders, **Then** it displays Repos-focused hints (Detail `Enter`/`i`, Select `Space`, Manage Lists `m`, Sort `s`, Reorder `Alt+↑/↓` when in a Star List, Filter `/`, Open `o`, Help `?`).
4. **Given** one or more repositories are multi-selected via `Space`, **When** the bottom ribbon renders, **Then** it switches to a visually highlighted **Selection Mode** ribbon showing the exact count and batch actions (e.g., `3 selected | [m] Assign to Lists [Space] Toggle [Esc] Clear`).
5. **Given** the active Star List has an unpushed local reorder (dirty state) and Selection Mode is not overriding it (or alongside it), **When** the bottom ribbon renders, **Then** it prominently surfaces the Push (`p`) and Undo (`u`) actions so the user immediately sees how to commit or revert their staged order.
6. **Given** a narrow terminal (e.g., 60–80 columns), **When** the bottom ribbon renders, **Then** hints truncate or prioritize gracefully without panicking or corrupting the layout.

---

### User Story 3 - Dynamic Content-Aware Modal Sizing & Vertical Scrolling (Priority: P2)

As a `gh-starry` user, I want every modal (especially Manage Lists, Push Order confirmation, Help, Repo Detail, and Account Auth) to size itself dynamically to its actual content and current terminal dimensions, with vertical scrolling when content exceeds available height, so text is never cut off and modals never have excessive empty padding at the bottom.

**Why this priority**: Fixed hardcoded modal dimensions clip long list names, long warnings, or tall content on smaller terminals, while leaving awkward empty space on short content.

**Independent Test**: Can be verified by rendering each modal variant with short content, long content, and many items across minimum (60×16), standard (100×30), and large (160×50) terminal sizes, asserting no text clipping, no excessive trailing empty rows, and working vertical scroll when content overflows.

**Acceptance Scenarios**:

1. **Given** the user opens the Manage Lists (`m`) modal with 2 Star Lists, **When** the modal renders, **Then** its height fits the 2 entries plus borders and footer hints snugly without excessive empty padding at the bottom, and its width accommodates the longest list name (clamped to terminal bounds).
2. **Given** the user opens the Manage Lists (`m`) modal with 30 Star Lists on a 20-row terminal, **When** the modal renders and the user navigates down with `j`/`Down`, **Then** the modal height clamps cleanly within the terminal bounds and the list scrolls vertically to keep the selected item visible.
3. **Given** the user opens the Confirm Push Order (`p`) modal with a long Star List name or a rate-limit warning, **When** the modal renders, **Then** the width and height expand dynamically (with wrapping when clamped to terminal width) so no text is cut off and no excessive blank rows appear below the action hints.
4. **Given** the user opens the Help (`?`) modal or Repo Detail (`i`/`Enter`) modal on a small terminal (e.g., 60×16), **When** the content height exceeds the clamped modal inner height, **Then** the user can scroll vertically using `j`/`k` or `Up`/`Down` (and `PgUp`/`PgDn`) with a clear scroll indicator or clean clipping.
5. **Given** any other modal (Create List, Rename List, Confirm Delete, Sort Picker, Push In Progress, Confirm Quit, Export, Account Auth), **When** rendered at any supported terminal size (`>= 60×16`), **Then** its dimensions are computed dynamically from its actual content and clamped cleanly to terminal bounds without panics or clipped action hints.

---

### Edge Cases

- What happens when the terminal is resized while a modal is open? The modal recomputes its dynamic width and height on the next render frame, clamping scroll offsets so the viewport never scrolls past the end of content.
- What happens when the user is typing in a text-input modal (`CreateList`, `RenameList`, `Export`, `AccountAuth`) or in the filter input (`/`)? Character input MUST preserve exact case (`A` stays `A`, `a` stays `a`) — case-insensitive shortcut normalization applies ONLY to command shortcuts, never to text input fields.
- What happens when `Alt+Up` or `Alt+Down` is pressed while focused on the Lists pane, or in `All Stars` / `Uncategorized` (non-reorderable views)? It is a safe no-op (or shows the existing non-reorderable status message) with zero side effects.
- What happens when a Star List is both dirty (unsaved order) AND has multi-selected repos? Selection Mode takes priority for batch actions while still preserving visibility of the unsaved state in the header/ribbon, and clearing selection (`Esc`) immediately reveals the Unsaved Order ribbon.
- What happens when a modal has zero entries (e.g., Manage Lists with 0 Star Lists)? It renders a compact, centered empty-state message with action hints and no panic.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST map `Alt+Up` to move the highlighted repository up one position and `Alt+Down` to move it down one position in the staged local order of the active Star List (replacing `K` and `J`).
- **FR-002**: System MUST treat all single-letter command shortcuts in normal mode and non-text-input modals as case-insensitive (e.g., `j`/`J`, `k`/`K`, `h`/`H`, `l`/`L`, `m`/`M`, `n`/`N`, `d`/`D`, `p`/`P`, `u`/`U`, `a`/`A`, `e`/`E`, `o`/`O`, `i`/`I`, `q`/`Q`, `y`/`Y`).
- **FR-003**: System MUST preserve exact character case in all text-input contexts (`CreateList`, `RenameList`, `Export` path, `AccountAuth` token, and `/` filter input).
- **FR-004**: System MUST eliminate all uppercase vs. lowercase shortcut collisions:
  - Refresh/Sync vs. Rename Star List: `r`/`R` MUST trigger global Refresh/Sync; `c`/`C` (when a Star List is focused in the Lists pane) MUST open the Rename Star List modal.
  - Sort Picker vs. Reverse Order: `s`/`S` MUST open the Sort Picker modal; `v`/`V` MUST reverse the active Star List's staged order.
- **FR-005**: System MUST update the Help (`?`) modal and all inline keybinding hints across modals and status messages to reflect the new ergonomic keybindings accurately.
- **FR-006**: System MUST render a dynamically context-aware bottom keybinding ribbon that adapts to:
  1. **Selection Mode** (highest priority when `>= 1` repo is selected): visually highlighted ribbon showing selection count and batch actions (`[m] Assign to Lists`, `[Space] Toggle`, `[Esc] Clear`).
  2. **Unsaved Order State** (when active Star List has unpushed local reorders and Selection Mode is inactive): clearly surfaces `[p] Push Order` and `[u] Undo Order` alongside core navigation/reorder hints.
  3. **Focused Pane Context** (when neither Selection Mode nor Unsaved Order overrides): distinct hint sets for **Views** (All Stars / Uncategorized), **Lists** (Star Lists), and **Repos** (repository table).
- **FR-007**: System MUST compute width and height dynamically for every modal from its actual content (title, body lines/items, wrapped line count, footer hints, and borders) and the current terminal area, clamping cleanly within terminal bounds with a margin.
- **FR-008**: System MUST eliminate excessive trailing empty padding in all modals and prevent text cutoff by wrapping long prose lines when clamped to terminal width.
- **FR-009**: System MUST support vertical scrolling inside modals whose content exceeds the available clamped height (including Help, Repo Detail, Manage Lists, and any overflowed content modal), using `j`/`k`, `Up`/`Down`, and `PgUp`/`PgDn`, with scroll offsets clamped safely to content bounds.
- **FR-010**: All new layout, ribbon-selection, and modal-sizing calculations MUST be pure, deterministic, panic-free functions unit-tested without a TTY.

### Key Entities *(include if feature involves data)*

- **RibbonContext**: Pure representation of the active bottom ribbon mode (`SelectionMode { count }`, `UnsavedOrder`, `ViewsFocused`, `ListsFocused`, `ReposFocused { in_star_list }`), derived solely from `AppState`.
- **ModalDimensions**: Pure computed `(width, height, inner_width, inner_height, scrollable)` geometry derived from modal content lines/items and terminal `Rect`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of single-letter command shortcuts work identically in lowercase and uppercase across normal mode and all non-text-input modals, with zero uppercase/lowercase action collisions.
- **SC-002**: Reordering a repository inside a Star List succeeds via `Alt+Up` and `Alt+Down` without requiring Shift or Caps Lock.
- **SC-003**: Users can identify the primary actions for Views, Lists, Repos, Selection Mode, and Unsaved Order directly from the bottom ribbon without opening the Help (`?`) modal.
- **SC-004**: Every modal renders with zero clipped action hints and zero excessive trailing blank rows across minimum (60×16), standard (100×30), and large (160×50) terminal sizes.
- **SC-005**: Overflowing modals (such as Help on 60×16 or Manage Lists with 25+ lists) scroll smoothly to reveal 100% of their content without panics.
- **SC-006**: All four project quality gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) pass with zero warnings and zero new crate dependencies.

## Clarifications

### Session 2026-12-21

- Q: How should we separate Refresh/Sync (`r`) vs. Rename Star List (`R`) when single-letter shortcuts become case-insensitive? → A: Keep `r`/`R` for global Refresh/Sync, and bind `c`/`C` for Rename Star List (Lists pane).
- Q: How should we separate Sort Picker (`s`) vs. Reverse Order (`S`) when single-letter shortcuts become case-insensitive? → A: Keep `s`/`S` for Sort Picker, and bind `v`/`V` for Reverse Order (staged).

## Assumptions

- Terminal emulators forward `Alt+Up` and `Alt+Down` as `KeyModifiers::ALT` with `KeyCode::Up`/`KeyCode::Down` via `crossterm` (standard across macOS Terminal, iTerm2, Ghostty, Kitty, WezTerm, Alacritty, and Linux terminals).
- Existing `Ctrl+C` immediate quit behavior remains unchanged.
- No new crates are required; all dynamic modal sizing and ribbon formatting use existing `ratatui` and `crossterm` primitives.

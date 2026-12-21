# Feature Specification: Redesigned Help Modal and Responsive Bottom Keybinding Ribbon

**Feature Branch**: `fix/help-modal-and-responsive-ribbon`
**Created**: 2026-12-21
**Status**: Draft
**Input**: User description: "Redesigned Help Modal and Responsive Bottom Keybinding Ribbon"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Clean, Aligned Help Modal (Priority: P1)

As a `gh-starry` user pressing `?` to look up keyboard shortcuts, I want the Help modal to present keybindings and descriptions in a cleanly aligned, visually grouped two-column layout with a concise title and accurate wording, so I can scan shortcuts effortlessly without text colliding or wrapping awkwardly.

**Why this priority**: The Help modal is the primary discoverability surface for all TUI actions. Currently, long keybinding combinations bleed into the description column, the title redundantly repeats the application name (`gh-starry`), and the sidebar resize description inaccurately says "left sidebar" when only one sidebar exists.

**Independent Test**: Open the Help modal at standard (80×24), wide (140×40), and compact (60×20) terminal sizes. Verify that every keybinding sits in a consistently aligned left column with clear horizontal padding before the right-column description, sections are cleanly grouped with visual hierarchy, the title omits `gh-starry`, and the sidebar resize description refers to `sidebar` (not `left sidebar`).

**Acceptance Scenarios**:

1. **Given** the user opens the Help modal (`?`), **When** the modal renders at any supported terminal width, **Then** all keybinding labels occupy a consistently aligned left column whose width is computed from the keybinding entries plus clean horizontal padding, so no keybinding text ever collides with or bleeds into its description.
2. **Given** the Help modal is open, **When** the user reads the modal title, **Then** the title displays a concise, clean heading (`Help` or `Keyboard Shortcuts` with close/scroll hints) without the redundant `gh-starry` application name.
3. **Given** the Help modal is open, **When** the user reads the Navigation section, **Then** the `[ / ]` shortcut description refers to `sidebar` (e.g., `Shrink / widen sidebar split`) rather than `left sidebar`.
4. **Given** the Help modal is open on a short terminal where content exceeds the viewport height, **When** the user scrolls with `j`/`k` or arrow keys, **Then** the modal scrolls smoothly, displays scroll instructions in the title without `gh-starry`, and preserves two-column alignment throughout.
5. **Given** the Help modal is open on a narrow terminal where a description exceeds the remaining right-column width, **When** the description wraps, **Then** wrapped continuation lines remain visually distinct and readable without breaking the section structure.

---

### User Story 2 - Responsive Bottom Keybinding Ribbon (Priority: P1)

As a `gh-starry` user resizing my terminal window or working in split panes, I want the bottom keybinding ribbon to dynamically fit the available terminal width—showing full priority-ordered hints on wide terminals and gracefully omitting lower-priority items on narrower terminals—so keybinding hints are never clipped mid-word and `[?] Help` remains accessible whenever space permits.

**Why this priority**: In real-world terminal usage (tmux splits, IDE drawers, laptop screens), static ribbon strings get truncated mid-word on narrow terminals while underutilizing space on wide terminals. A width-aware, priority-ordered ribbon eliminates visual corruption and keeps the most important actions visible at every width.

**Independent Test**: Render the bottom keybinding ribbon across all active ribbon contexts (`SelectionAndUnsaved`, `SelectionMode`, `UnsavedOrder`, `ViewsFocused`, `ListsFocused`, `ReposFocused` in/out of a Star List) at widths ranging from very narrow (10, 20, 40, 60 columns) to standard (80, 100 columns) to wide (120, 160 columns). Verify zero mid-word clipping at every width, strict priority-ordered inclusion, and `[?] Help` fallback behavior on narrow widths.

**Acceptance Scenarios**:

1. **Given** the terminal is wide enough to fit all hints for the active context, **When** the bottom ribbon renders, **Then** all priority-ordered keybinding items for that context are displayed in full with consistent spacing and `[?] Help` at the trailing end.
2. **Given** the user resizes the terminal narrower so not all hints fit, **When** the bottom ribbon renders, **Then** lower-priority items are dropped cleanly as whole items (never clipped mid-key or mid-label), while higher-priority context actions and `[?] Help` remain visible.
3. **Given** the terminal is very narrow (only enough room for the help hint, e.g., 10–18 columns), **When** the bottom ribbon renders, **Then** it gracefully falls back to displaying `[?] Help` without clipping.
4. **Given** the terminal is extremely narrow (narrower than `[?] Help` itself), **When** the bottom ribbon renders, **Then** it renders cleanly without panicking or overflowing the terminal area.
5. **Given** the user is in a high-urgency mode (`UnsavedOrder`, `SelectionMode`, or `SelectionAndUnsaved`), **When** the terminal is narrowed, **Then** the primary mode actions (e.g., `[p] Push`, `[z] Reset`, `[m] Assign`, `[Esc] Clear`) have the highest priority and are retained before secondary navigation or utility hints.

---

### Edge Cases

- **Platform-specific reorder keybinding**: On macOS (`Opt+↑/↓`) vs. Linux/Windows (`Alt+↑/↓`), column width calculation in the Help modal and item width calculation in the bottom ribbon must measure the actual rendered display width (accounting for Unicode arrows `↑`/`↓`), not raw byte length.
- **Unicode display width**: Both the Help modal keybinding column and the responsive ribbon must measure visible character width (terminal columns), not `String::len()` (UTF-8 byte count), so multi-byte glyphs like `↑`, `↓`, or `·` never misalign columns or cause off-by-one clipping.
- **Zero-width or tiny terminal**: Rendering the Help modal or bottom ribbon when `width == 0` or `height == 0` must never panic or underflow.
- **Long descriptions in Help modal on narrow terminals**: If the terminal is too narrow to fit the full keybinding column + padding + description on one line, the layout must still degrade gracefully without panicking or dropping keybindings.
- **Context transitions**: Switching focus between Views, Lists, Repos, Selection Mode, and Unsaved Order must immediately recompute the responsive ribbon for the new context at the current terminal width.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The Help modal MUST present shortcuts in structured sections (`Navigation`, `Organizing Star Lists`, `Sorting & Pushing Order`, `Account & Utilities`) with distinct visual styling for section headers, keybinding badges/labels, and descriptions.
- **FR-002**: The Help modal MUST dynamically compute the left keybinding column width from the maximum display width of all keybinding entries plus consistent horizontal padding, ensuring zero overlap or bleed between keybindings and descriptions.
- **FR-003**: The Help modal title MUST omit the redundant `gh-starry` application name and use a concise, clean title (e.g., `Help (? or Esc to close)` and `Help ([j/k] Scroll, Esc to close)` when scrollable).
- **FR-004**: The Help modal shortcut description for `[ / ]` MUST say `sidebar` instead of `left sidebar` (e.g., `Shrink / widen sidebar split`).
- **FR-005**: The Help modal MUST continue to support vertical scrolling (`j`/`k`, `Up`/`Down`, `PgUp`/`PgDn`) when the modal content exceeds the available terminal height, without breaking column alignment.
- **FR-006**: The bottom keybinding ribbon MUST represent each context's keybindings as an ordered list of discrete, priority-ranked items (key label, action label, and visual style) rather than a single flat unbreakable string.
- **FR-007**: The bottom keybinding ribbon MUST dynamically select which items to render based on the available terminal width (`area.width`), measuring exact visible column width (Unicode-aware) so no item is ever truncated mid-word.
- **FR-008**: When the available width cannot fit all items for the active context, the bottom ribbon MUST drop lower-priority items cleanly while reserving space for `[?] Help` whenever `[?] Help` fits within the available width.
- **FR-009**: When only `[?] Help` fits within the available width, the bottom ribbon MUST display `[?] Help` as a clean fallback. When even `[?] Help` does not fit, the ribbon MUST render empty without panicking.
- **FR-010**: On wide terminals, the bottom ribbon MUST display the full set of priority-ordered hints for the active context, including helpful secondary actions (such as `[q] Quit` or `[a] Account` where appropriate) without leaving excessive awkward empty space or cluttering narrow screens.
- **FR-011**: Both the Help modal and the responsive bottom ribbon MUST remain pure view functions driven solely by `AppState` and the render `Rect`, with zero panics (`unwrap`/`expect` denied) and no new external crate dependencies.

### Key Entities

- **Help Section & Entry**: A structured grouping of keyboard shortcuts, each containing a section title and a list of `(keys, description)` pairs used to compute uniform column alignment.
- **Ribbon Item**: A discrete keybinding hint consisting of a key token (e.g., `[p]`), an action label (e.g., `Push`), a style category (standard key hint vs. unsaved/accent hint), and an implicit or explicit priority rank within its `RibbonContext`.

## Assumptions

- Existing keybindings and their functional behavior in `update.rs` are unchanged; this feature updates only the Help modal presentation and the bottom keybinding ribbon rendering.
- `unicode-width` is either already transitively available via `ratatui` or standard display-width helpers (`Span::width()` / `Line::width()` in `ratatui`) can be used directly without adding any new crates to `Cargo.toml`.
- The Help modal title will use ` Help (? or Esc to close) ` (and ` Help ([j/k] Scroll, Esc to close) ` when scrollable), keeping it concise and consistent with other modals in `gh-starry`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of Help modal shortcut rows align their descriptions at the exact same horizontal column across all sections, with at least 2 spaces of separation from the longest keybinding label.
- **SC-002**: Zero occurrences of `gh-starry` in the Help modal title and zero occurrences of `left sidebar` in the Help modal text.
- **SC-003**: Across all 7 `RibbonContext` variants and every terminal width from 0 to 200 columns, 0% of rendered bottom ribbon lines exceed `area.width` and 0% clip a keybinding or label mid-word.
- **SC-004**: At narrow widths where `[?] Help` fits (≥ 9 columns), `[?] Help` is present in 100% of rendered bottom ribbon lines.
- **SC-005**: All 4 mandatory project quality gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) pass with zero warnings and deterministic unit tests covering both Help modal alignment and responsive ribbon width breakpoints.

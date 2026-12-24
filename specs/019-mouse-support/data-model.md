# Data Model: First-Class Mouse Support with Keyboard-First Ergonomics

**Feature**: `019-mouse-support`  
**Date**: 2026-12-23

## Pure Layout & Hit-Testing Structures

### `LayoutHitMap` (`src/ui/hit_map.rs`)
Computed purely from `(area: Rect, state: &AppState)`:
- `too_small: bool` — true when `area.width < MIN_TERMINAL_WIDTH || area.height < MIN_TERMINAL_HEIGHT` (all mouse events ignored).
- `views_area: Rect` — left sidebar "Views" sub-pane inner rows (`All Stars`, `Unlisted`).
- `lists_area: Rect` — left sidebar "Star Lists" sub-pane outer/inner bounds.
- `lists_content: Rect` — inner row area for Star Lists (maps `y - lists_content.y` to visible page row index).
- `repos_area: Rect` — right repository table outer bounds.
- `repos_content: Rect` — inner row area below table header (maps `y - repos_content.y` to visible page row index).
- `detail_area: Rect` — bottom Repo Details pane bounds.
- `modal_area: Option<Rect>` — outer `Rect` of the currently active modal when `state.modal != ModalState::None`.
- `modal_content: Option<Rect>` — inner selectable list/scrollable content `Rect` of the active modal when applicable.

### `MouseTarget` (internal enum for hit-testing)
- `ViewsRow(usize)` — row index in Views (`0` = All Stars, `1` = Unlisted)
- `ListsRow(usize)` — visible row offset within current Star Lists page
- `ListsPane` — inside Star Lists pane but not on a populated row
- `ReposRow(usize)` — visible row offset within current Repos page
- `ReposPane` — inside Repos pane but not on a populated row
- `DetailPane` — inside bottom Detail pane
- `ModalItem(usize)` — clickable item index inside list/picker modal (`ManageLists`, `SortPicker`, `ThemePicker`)
- `ModalBody` — inside modal bounds (for scrolling or absorbing clicks)
- `ModalBackdrop` — outside `modal_area` while a modal is open
- `None` — non-interactive border/padding/header/footer

## New `Action` Variants (`src/app/action.rs`)
Minimal, focused pure actions routed through `app::update()`:
- `SelectViewRow(usize)` — focus Lists pane and select a Views row (`All Stars` or `Unlisted`)
- `SelectListRow(usize)` — focus Lists pane and select the `i`-th visible row on the current Lists page (no-op if out of bounds)
- `SelectRepoRow(usize)` — focus Repos pane and select the `i`-th visible row on the current Repos page (no-op if out of bounds)
- `ScrollLists { delta: i16 }` — scroll/move Star Lists selection up (`< 0`) or down (`> 0`) clamped to bounds without requiring prior focus
- `ScrollRepos { delta: i16 }` — scroll/move Repos selection up (`< 0`) or down (`> 0`) clamped to bounds without requiring prior focus
- `ModalClickItem(usize)` — select (or toggle, in `ManageLists`) the clicked item in list/picker modals (`ManageLists`, `SortPicker`, `ThemePicker`)
- `ModalScroll { delta: i16 }` — scroll scrollable modals (`Help`, `RepoDetail`, `ListDetail`, `ManageLists`, `SortPicker`, `ThemePicker`) clamped to valid bounds

Existing `Action` variants reused directly:
- `Action::FocusLists`, `Action::FocusRepos`, `Action::ModalCancel` (for non-blocking backdrop click)

## State Invariants
- No new mutable pointer/hover/drag fields are added to `AppState` (hover, press, double-click, and drag-to-resize are out of scope per Q1 Option D).
- Every mouse action respects existing `AppState` invariants (active filter, current page offset, selection clamping, dirty reorder state, sync/push guards).

# Research & Design Decisions: Repo Details Pane Resizing, Restored Modal Topics, and Generic Modal Behavior

**Feature**: `015-details-pane-generic-modals`  
**Date**: 2026-12-22

## Decision 1: Bottom Repo Details Pane Height Representation & Clamping

- **Decision**: Store `detail_pane_height: u16` in `AppState` (default `5` rows including borders, matching the current fixed `Constraint::Length(5)`), with `MIN_DETAIL_PANE_HEIGHT = 4` (2 border rows + 1 lists line + 1 description line) and a dynamic upper bound computed by `compute_detail_pane_height(terminal_height, requested_height)` that reserves at least `1` header row, `1` ribbon row, and `MIN_WORKSPACE_HEIGHT = 6` rows for the sidebar/repos workspace (and caps at 50% of terminal height).
- **Rationale**: Row-based height (step = `1` row per `{` / `}` keypress) feels immediate and predictable for vertical text panes (unlike percentage steps which can skip rows or stall on small terminals). Clamping against `terminal_height` guarantees `compute_pane_page_sizes(terminal_height, detail_pane_height)` never underflows and keeps the repository table usable.
- **Alternatives considered**: Percentage-based height (rejected because 1%–5% steps feel uneven on 24–40 row terminals and require overshoot-prevention logic).

## Decision 2: Bottom Repo Details Pane Content

- **Decision**: Display only two non-redundant sections inside the bottom pane:
  1. `Lists: [list-a] [list-b]` (or `Lists: Uncategorized` in muted style), wrapped or truncated cleanly.
  2. Full repository description rendered with `Paragraph::wrap(Wrap { trim: true })` so it naturally fills all remaining inner rows of the pane as the user grows it with `}`.
  Omit stars, primary language, updated date, URL, and topics (topics belong in the Repo Details Modal per spec).
- **Rationale**: Directly satisfies FR-001 and FR-002; eliminates duplication with the Repos table columns and makes vertical resizing immediately valuable for reading long descriptions.
- **Alternatives considered**: Showing topics in the bottom pane as well (rejected: user explicitly asked to restore topics in the Repo Details Modal and keep the bottom pane focused on list memberships and full description).

## Decision 3: Restoring Topics in Repo Details Modal

- **Decision**: In `src/ui/modal/details.rs::build_repo_detail_lines`, re-add the `Topics:` line styled with the existing `theme::badge_topic()` helper whenever `!repo.topics.is_empty()`, and omit the line completely when `repo.topics.is_empty()`. Also display `Updated: <date>` alongside Stars and Language badges so all repository metadata is present in the modal.
- **Rationale**: `theme::badge_topic()` already exists in `src/ui/theme.rs` (line 123); omitting the line when empty satisfies FR-006 cleanly.

## Decision 4: Generic Modal Behavior & Removal of Modal Resizing

- **Decision**: Introduce a shared `render_scrollable_modal` helper in `src/ui/modal/mod.rs` built on `compute_paragraph_modal_dims` and `lines_wrapped_height`. It handles:
  - Content-aware centered `Rect` clamped to terminal bounds
  - `Clear` + rounded `Block` with title and optional right-aligned scroll indicator (`↑↓ X/Y`)
  - Optional pinned 1-row footer inside the modal border
  - Wrapped `Paragraph` with clamped vertical scroll
  Drive `RepoDetail`, `ListDetail`, `Help`, `ConfirmDeleteList`, `ConfirmPush`, `ConfirmQuit`, and `PushInProgress` through this unified helper (or its non-scrolling variant). Keep specialized interactive modals (`ManageLists`, `SortPicker`, `ListForm`, `Export`, `AccountAuth`) using the shared centering/clamping/border helpers while preserving their inner interactive widgets.
  Delete `compute_detail_modal_rect`, `ResizeModal*` actions, and `repo_detail_width_pct` / `repo_detail_height_pct` state fields.
- **Rationale**: Eliminates duplicated modal layout/scroll/border code, removes over-engineered modal resize state, and guarantees consistent behavior across all modals on small terminals.

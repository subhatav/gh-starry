# Research: UI Alignment Fixes, Resize Clamping, Sync Loader Deduplication, and Redesigned Repo Detail Modal

## 1. Split-Pane Resize Clamping (`[` / `]`)

- **Decision**: Track `terminal_width: u16` (and `terminal_height: u16`) in `AppState` (initialized from `terminal.size()` and updated via `Action::Resize { width, height }` on `Event::Resize`), and compute the exact effective percentage bounds `[effective_min_pct, effective_max_pct]` from `compute_sidebar_width` bounds (`MIN_SIDEBAR_COLS`, `MAX_SIDEBAR_COLS`, `MIN_REPOS_COLS`) whenever `ResizeSidebarShrink`, `ResizeSidebarGrow`, or `Resize` runs.
- **Rationale**: `compute_sidebar_width(total_width, pct)` caps visual width at `min(total_width - MIN_REPOS_COLS, MAX_SIDEBAR_COLS)`. On wide terminals (e.g., 160 cols), `MAX_SIDEBAR_COLS` (52 cols) is reached at ~33%, while `MAX_SIDEBAR_PCT` is 45%. Clamping `sidebar_width_pct` directly to the effective visual min/max percentage for `state.terminal_width` ensures pressing `]` past the visual max never accumulates dead overshoot, so the very first `[` keypress always visibly narrows the sidebar (and symmetrically for `[` then `]`).
- **Alternatives considered**:
  - *Store sidebar width in columns instead of percentage*: Loses proportional scaling when the terminal window is resized. Keeping `sidebar_width_pct` clamped to effective visual bounds preserves proportional resizing while eliminating dead keypresses.

## 2. Views / Lists Sidebar Alignment & Switching

- **Decision**: Reserve a fixed 2-character leading gutter on every row in both Views and Lists panes (using `ratatui::widgets::HighlightSpacing::Always` or explicit `"▸ "` / `"  "` row prefixes), and preserve seamless `Up`/`Down` (`j`/`k`) boundary traversal plus `Tab`/`Shift+Tab` focus cycling.
- **Rationale**: `ratatui::widgets::List` defaults to `HighlightSpacing::WhenSelected`, which omits the 2-column `highlight_symbol` gutter whenever `ListState::selected()` is `None` (the unfocused sidebar box). Switching to `HighlightSpacing::Always` (or explicit fixed-width gutter) guarantees 0 columns of horizontal shift when focus moves between Views, Lists, and Repositories without altering selection logic.
- **Alternatives considered**:
  - *Custom manual padding per `ListItem`*: Works, but `HighlightSpacing::Always` is native to `ratatui::widgets::List` and keeps highlight symbol rendering idiomatic and zero-allocation.

## 3. Startup Sync Loader Deduplication

- **Decision**: Gate the top header bar's sync spinner/progress in `src/ui/header.rs` on `state.sync_status == SyncStatus::Loading && state.has_synced_once`. Keep `src/ui/repos_pane.rs` showing the centered animated spinner + detailed progress when `state.sync_status == SyncStatus::Loading && !state.has_synced_once && visible.is_empty()`.
- **Rationale**: `AppState` already tracks `has_synced_once: bool` (set to `true` on `Action::SyncCompleted`). Gating the header indicator on `has_synced_once` ensures initial boot displays only the centered main-pane loader while background refreshes (`r`) display only the top header spinner, with zero new state fields.
- **Alternatives considered**:
  - *Separate `SyncPhase` enum*: Unnecessary complexity when `has_synced_once` + `SyncStatus::Loading` already captures the exact two states cleanly.

## 4. Compact Bottom Detail Bar & Redesigned Resizable Repo Detail Modal

- **Decision**:
  - **Bottom detail bar** (`src/ui/detail_pane.rs`): Replace `Wrap { trim: true }` multi-line wrapping with Unicode-safe single-line truncation ending in `...` (using char-boundary-safe width calculation) so the bottom detail area stays compact and predictable.
  - **Repo Detail modal** (`src/ui/modal.rs`, `src/app/state.rs`, `src/app/update.rs`, `src/main.rs`):
    - Add `detail_modal_size_pct: u16` (default `70`, step `5`, min `50`, max `95`) on `AppState` so the user's chosen proportional size persists across modal openings for the current session (and resets to `70` on `0`).
    - Add `Action::ResizeModalGrow`, `Action::ResizeModalShrink`, `Action::ResizeModalReset` mapped in `ModalState::RepoDetail` from `+`/`=`, `-`, and `0`.
    - Redesign `render_repo_detail` with:
      1. Clean title header (`owner/name`) + keybinding footer (`[j/k/PgUp/PgDn] Scroll  [+/-/0] Resize  [Esc] Close`).
      2. Styled metadata badge pills for stars (` N`), primary language, topics, and Star List memberships (omitting empty badges cleanly).
      3. Full word-wrapped description body with vertical scrolling (`scroll: u16`), clamped to max scroll offset, and a visible scroll indicator when content overflows.
- **Rationale**: Keeps all state transitions pure in `update.rs`, requires zero new crates (uses `ratatui` + `crossterm` only), avoids unnecessary `.clone()` in `view()`, and satisfies all Elm/TEA and Constitution constraints.
- **Alternatives considered**:
  - *Independent width/height resize*: Rejected by user during clarification (Option A selected: proportional `+`/`-`/`0` with session memory).

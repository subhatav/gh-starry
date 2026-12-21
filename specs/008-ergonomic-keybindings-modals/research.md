# Research & Design Decisions: Ergonomic Keybindings, Selection-Mode Ribbon, and Dynamic Modal Sizing

## 1. Keybinding Ergonomics & Case-Insensitivity

- **Decision**: Normalize `KeyCode::Char(ch)` via `ch.to_ascii_lowercase()` in `map_key_to_action` for `ModalState::None` (when `!state.filter_editing`) and all non-text-input modals (`ConfirmDeleteList`, `ConfirmPush`, `ConfirmQuit`, `SortPicker`, `RepoDetail`, `Help`, `ManageLists`).
- **Rationale**: Eliminates Caps Lock and Shift friction completely while preserving exact character case in all text-input contexts (`CreateList`, `RenameList`, `Export`, `AccountAuth`, and `/` filter input).
- **Reordering**: Check `(KeyCode::Up, KeyModifiers::ALT)` -> `Action::MoveRepoUp` and `(KeyCode::Down, KeyModifiers::ALT)` -> `Action::MoveRepoDown` before plain `KeyCode::Up` / `KeyCode::Down`.
- **Resolved Collisions**:
  - `r`/`R` -> global `Action::Refresh`; `c`/`C` (when `PaneFocus::Lists`) -> `Action::OpenRenameListModal`.
  - `s`/`S` -> `Action::OpenSortPicker`; `v`/`V` -> `Action::ReverseOrder`.
  - `d`/`D` (Lists pane) -> `Action::OpenDeleteListModal`; `p`/`P` -> `Action::OpenPushConfirm`; `a`/`A` -> `Action::OpenAccountModal`; `u`/`U` -> `Action::UndoOrder`.
- **Alternatives considered**: Context-aware `r` (rejected by user in favor of strictly global `r` + `c` for Rename); Reverse inside Sort Picker (rejected by user in favor of dedicated `v`/`V`).

## 2. Dynamically Context-Aware Bottom Ribbon

- **Decision**: Introduce a pure `RibbonContext` enum in `src/ui/detail_pane.rs` derived solely from `&AppState`:
  1. `SelectionMode { count: usize }` — when `!state.selected_repo_ids.is_empty()` (highest priority). Styled with a distinct selection highlight bar showing `{count} selected | [m] Assign to Lists  [Space] Toggle  [Esc] Clear`.
  2. `UnsavedOrder` — when active sidebar entry is a Star List with unpushed local order (`state.is_active_list_dirty()`). Prominently highlights `[p] Push Order  [u] Undo Order` alongside `[Alt+↑/↓] Reorder  [s] Sort  [v] Reverse  [?] Help`.
  3. `ViewsFocused` — when `state.focus == PaneFocus::Lists` and active sidebar entry is `AllStars` or `Uncategorized`.
  4. `ListsFocused` — when `state.focus == PaneFocus::Lists` and active sidebar entry is `SidebarEntry::List(_)`. Shows `[n] New  [c] Rename  [d] Delete  [Tab] Repos  [r] Sync  [?] Help`.
  5. `ReposFocused { in_star_list: bool }` — when `state.focus == PaneFocus::Repos`. Shows `[Enter/i] Detail  [Space] Select  [m] Lists  [s] Sort` + (`[Alt+↑/↓] Reorder  [v] Reverse` when `in_star_list`) + `[/] Filter  [o] Open  [?] Help`.
- **Rationale**: Pure function of `&AppState` with zero heap cloning in `view()`, immediately testable via `TestBackend` across all 5 modes and narrow terminals (60–80 cols).

## 3. Dynamic Content-Aware Modal Sizing & Vertical Scrolling

- **Decision**: Replace fixed `centered_rect(W, H, area)` calls with a pure `compute_modal_rect(title_width, content_width, content_height, terminal_area)` helper plus `wrapped_line_count(text, inner_width)` in `src/ui/modal.rs`:
  - `width = max(title_width + 4, content_width + 4)` clamped to `[min_w, terminal_area.width.saturating_sub(2)]`.
  - `height = content_height + 2` (for top/bottom borders) clamped to `[min_h, terminal_area.height.saturating_sub(2)]`.
  - When `content_height > inner_height`, enable vertical scrolling (`Paragraph::scroll((scroll, 0))` for prose modals like `Help` and `RepoDetail`, and `ListState` auto-scrolling for list modals like `ManageLists` and `SortPicker`), and append a compact scroll hint (`[j/k] Scroll`) in the footer or title.
  - Extend `ModalState::Help { scroll: u16 }` so `Help` scrolls cleanly on 60×16 terminals just like `RepoDetail { scroll: u16 }`.
- **Rationale**: Eliminates both clipped text on small terminals and awkward blank bottom padding on short modals, with zero new dependencies and 100% deterministic unit tests.

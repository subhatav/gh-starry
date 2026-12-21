# Data Model: Ergonomic Keybindings, Selection-Mode Ribbon, and Dynamic Modal Sizing

## 1. `RibbonContext` (`src/ui/detail_pane.rs`)

Pure view-model derived from `&AppState`:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RibbonContext {
    SelectionMode { count: usize },
    UnsavedOrder,
    ViewsFocused,
    ListsFocused,
    ReposFocused { in_star_list: bool },
}
```

**Derivation priority**:
1. `!state.selected_repo_ids.is_empty()` → `SelectionMode { count: state.selected_repo_ids.len() }`
2. `state.is_active_list_dirty()` → `UnsavedOrder`
3. `state.focus == PaneFocus::Lists` & `SidebarEntry::List(_)` → `ListsFocused`
4. `state.focus == PaneFocus::Lists` & (`AllStars` | `Uncategorized`) → `ViewsFocused`
5. `state.focus == PaneFocus::Repos` → `ReposFocused { in_star_list: matches!(state.active_sidebar_entry(), SidebarEntry::List(_)) }`

## 2. `ModalDimensions` (`src/ui/modal.rs`)

Pure geometry struct for content-aware modal layout:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModalDimensions {
    pub rect: Rect,
    pub inner_width: u16,
    pub inner_height: u16,
    pub scrollable: bool,
}
```

**Invariants**:
- `rect.width <= terminal_area.width.saturating_sub(2)` (or `terminal_area.width` when `< 2`)
- `rect.height <= terminal_area.height.saturating_sub(2)` (or `terminal_area.height` when `< 2`)
- `inner_width = rect.width.saturating_sub(2)`
- `inner_height = rect.height.saturating_sub(2)`
- `scrollable = required_content_height > inner_height`

## 3. `ModalState` & `Action` Updates (`src/app/state.rs`, `src/app/action.rs`)

- `ModalState::Help { scroll: u16 }` (upgraded from unit variant `ModalState::Help` so Help is vertically scrollable on compact terminals).
- `Action::ModalPageUp` and `Action::ModalPageDown` for page-step scrolling inside scrollable modals (`Help`, `RepoDetail`, `ManageLists`).

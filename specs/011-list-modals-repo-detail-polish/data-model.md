# Data Model: Unified Star List Create/Edit & Details Modals and Compact Resizable Repo Detail Modal

## State Types (`src/app/state.rs`)

### `ListFormMode`
- `Create` — creating a new GitHub Star List.
- `Edit { list_id: String }` — editing an existing Star List identified by `list_id`.

### `ListFormField` (replaces `EditListField`)
- `Name` — required single-line text input (non-empty after `.trim()`).
- `Description` — optional text input.
- `Privacy` — boolean toggle (`false` = Public, `true` = Private), toggled with `Space`.
- Methods: `next(self) -> Self`, `prev(self) -> Self` (cyclic across `Name -> Description -> Privacy -> Name`).

### `ModalState` (updated variants)
- **Removed**: `CreateList { name, error }`, `EditList { list_id, name, description, is_private, focused_field, error }`.
- **Added**:
  - `ListForm { mode: ListFormMode, name: String, description: String, is_private: bool, focused_field: ListFormField, error: Option<String> }`
  - `ListDetail { scroll: u16 }`
- **Updated**:
  - `RepoDetail { scroll: u16 }` (sizing state stored on `AppState` or inside `RepoDetail`; storing `width_pct: u16` and `height_pct: Option<u16>` inside `ModalState::RepoDetail` keeps geometry self-contained and automatically resets to compact default on close!).
    - Default on open: `scroll: 0, width_pct: 58, height_pct: None` (`None` = compact content-fit height).

## Actions & Effects (`src/app/action.rs`)

### `Action` (additions/updates)
- `OpenListDetail` — opens `ModalState::ListDetail { scroll: 0 }` when focused on `PaneFocus::Lists`.
- `ListFormNextField` / `ListFormPrevField` / `ListFormTogglePrivacy` (renamed from `EditList*` for DRY clarity).
- `WidenRepoDetail` (`]`), `NarrowRepoDetail` (`[`), `GrowRepoDetail` (`+` / `=`), `ShrinkRepoDetail` (`-`), `ResetRepoDetailSize` (`0`).

### `Effect` (updated)
- `CreateList { name: String, description: Option<String>, is_private: bool }` (extended from `CreateList { name: String }`).
- `UpdateList { list_id: String, name: String, description: Option<String>, is_private: bool }` (unchanged).

## Geometry Clamping Invariants (`src/ui/modal.rs`)

- `DEFAULT_REPO_DETAIL_WIDTH_PCT: u16 = 58`
- `MIN_MODAL_WIDTH_PCT: u16 = 35`, `MAX_MODAL_WIDTH_PCT: u16 = 95`, `RESIZE_STEP_PCT: u16 = 5`
- `MIN_MODAL_HEIGHT_PCT: u16 = 25`, `MAX_MODAL_HEIGHT_PCT: u16 = 95`
- For any terminal `area: Rect`:
  - `width = (area.width * width_pct / 100).clamp(min_w, area.width)` where `min_w = 24.min(area.width)`
  - `height`:
    - When `height_pct` is `None` (compact content-fit): `content_rows.saturating_add(3).clamp(min_h, max_default_h)` where `max_default_h = (area.height * 65 / 100).max(min_h).min(area.height)`
    - When `height_pct` is `Some(pct)`: `(area.height * pct / 100).clamp(min_h, area.height)`
  - Centered within `area` using `saturating_sub` so no arithmetic underflow or out-of-bounds `Rect` is ever possible, even at `40×12` or smaller.

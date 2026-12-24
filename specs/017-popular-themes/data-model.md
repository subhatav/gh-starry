# Data Model: Popular Themes & Semantic Theme Tokens

**Feature**: `017-popular-themes` | **Date**: 2026-12-22

## Domain Entities (`src/domain/theme.rs`)

### `ThemeFamily`
- **Variants**: `GitHub`, `Gruvbox`
- **Ordering**: Fixed `ALL: [ThemeFamily; 2] = [ThemeFamily::GitHub, ThemeFamily::Gruvbox]`
- **Methods**:
  - `label(self) -> &'static str` (`"GitHub"`, `"GruvBox"`)
  - `next(self) -> Self` / `prev(self) -> Self` (wrapping 2D vertical navigation)

### `ThemeVariant`
- **Variants**: `Dark`, `Light`
- **Methods**:
  - `label(self) -> &'static str` (`"Dark"`, `"Light"`)
  - `toggle(self) -> Self` (2D horizontal navigation via `←`/`→` or `h`/`l`)

### `ThemeId`
- **Fields**:
  - `family: ThemeFamily`
  - `variant: ThemeVariant`
- **Default**: `ThemeId { family: ThemeFamily::GitHub, variant: ThemeVariant::Dark }`
- **Methods**:
  - `display_name(self) -> String` (e.g., `"GitHub Dark"`, `"GruvBox Light"`)
  - `ALL: [ThemeId; 4]` (all 4 curated palettes for exhaustive testing)

## App State Extensions (`src/app/state.rs`, `src/app/action.rs`)

### `AppState`
- New field: `pub theme: ThemeId` (initialized to `ThemeId::default()` — GitHub Dark)

### `ModalState::ThemePicker`
- **Fields**:
  - `previous: ThemeId` — snapshot of `state.theme` when the modal opened, restored on `Esc`
  - `cursor_family: ThemeFamily` — currently highlighted family row
  - `cursor_variant: ThemeVariant` — currently highlighted variant column (`Dark` | `Light`)

### `Action`
- `Action::OpenThemePicker` — bound to `KeyCode::Char('t')` in normal mode

### State Transitions (`src/app/modal_update.rs`)
1. `OpenThemePicker` → sets `modal = Some(ModalState::ThemePicker { previous: state.theme, cursor_family: state.theme.family, cursor_variant: state.theme.variant })`.
2. `MoveUp` / `MoveDown` while in `ThemePicker` → updates `cursor_family = cursor_family.prev()/next()` and sets `state.theme = ThemeId { family: cursor_family, variant: cursor_variant }` (live preview).
3. `FocusLeft` / `FocusRight` (or `Left`/`Right`/`h`/`l`) while in `ThemePicker` → updates `cursor_variant = cursor_variant.toggle()` and sets `state.theme = ThemeId { family: cursor_family, variant: cursor_variant }` (live preview).
4. `Confirm` (`Enter`) while in `ThemePicker` → closes modal, keeps `state.theme`, sets brief success toast (`"Theme: <display_name>"`).
5. `Cancel` (`Esc`) while in `ThemePicker` → restores `state.theme = previous`, closes modal.

## UI Semantic Token Palette (`src/ui/theme.rs`)

### `ThemePalette`
A `const`-constructible struct of semantic `ratatui::style::Color` tokens resolved from `ThemeId`:

| Group | Tokens |
|-------|--------|
| Surfaces | `surface`, `surface_elevated`, `surface_subtle` |
| Typography | `text_primary`, `text_muted`, `text_on_accent` |
| Borders & Chrome | `border_focused`, `border_unfocused`, `modal_border` |
| Selection & Navigation | `accent`, `highlight_focused_bg`, `highlight_focused_fg`, `highlight_unfocused_bg`, `highlight_unfocused_fg`, `key_hint` |
| Semantic Status | `info`, `success`, `warning`, `error` |
| Badges & Pills | `badge_stars_bg`, `badge_stars_fg`, `badge_language_bg`, `badge_language_fg`, `badge_topic_bg`, `badge_topic_fg`, `badge_list_bg`, `badge_list_fg`, `selection_pill_bg`, `selection_pill_fg`, `unsaved_pill_bg`, `unsaved_pill_fg` |
| Future Interactive States | `hover_bg`, `hover_fg`, `active_press_bg`, `active_press_fg`, `animation_accent` |

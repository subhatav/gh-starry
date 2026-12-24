# Data Model: Help Modal & README Alignment

No persistent data or `AppState` schema changes are required. `ModalState::Help { scroll: u16 }` remains unchanged.

## Static View Structures (`src/ui/modal/help.rs`)

- **`HelpEntry`**:
  - `keys: &'static str` — Keybinding or mouse gesture label (compact Unicode arrow notation, OS-aware reorder key via `theme::reorder_help_keys()`).
  - `description: &'static str` — Concise action description aligned with `README.md`.
- **`HelpSection`**:
  - `title: &'static str` — Canonical section heading (`Navigation`, `Mouse`, `Star Lists`, `Sort & Order`, `Utilities`).
  - `entries: &'static [HelpEntry]` — Ordered rows within the section.

## Layout Partitioning (Two-Column Mode)

- **Left Column**: `["Navigation", "Mouse"]` (11 lines)
- **Right Column**: `["Star Lists", "Sort & Order", "Utilities"]` (13 lines)
- **Header Note**: 1 muted line (`All single-letter shortcuts are case-insensitive (normal mode & non-text modals).`) + 1 blank separator line.
- **Fallback (Single-Column Mode)**: Header note + all 5 sections in canonical order separated by blank lines, vertically scrollable via `render_scrollable_modal_with_hints`.

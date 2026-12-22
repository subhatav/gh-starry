# Data Model: Redesigned Help Modal and Responsive Bottom Keybinding Ribbon

**Feature**: `specs/013-help-modal-responsive-ribbon/spec.md`
**Date**: 2026-12-21

## View-Layer Types (Pure, Zero-I/O)

### 1. Help Modal Structures (`src/ui/modal.rs`)

- **`HelpEntry`**:
  - `keys: &'static str` — Keybinding label (e.g., `"PgUp / PgDn, Ctrl+u / Ctrl+d"`, `"j/k, Up/Down"`, `theme::reorder_help_keys()`).
  - `description: &'static str` — Concise action description (e.g., `"Shrink / widen sidebar split"`).
- **`HelpSection`**:
  - `title: &'static str` — Section heading (`"Navigation"`, `"Organizing Star Lists"`, `"Sorting & Pushing Order"`, `"Account & Utilities"`).
  - `entries: &'static [HelpEntry]` (or slice) — Ordered shortcut entries within the section.
- **Invariants**:
  - `max_key_width = max(Span::raw(entry.keys).width())` across all sections.
  - Gutter width = `2` spaces between the longest keybinding and the description column.
  - Every shortcut row renders as: `"  "` (2-space indent) + styled `keys` + `" ".repeat(max_key_width - key_width + 2)` + `description`.
  - Modal title omits `gh-starry`: `" Help (? or Esc to close) "` (non-scrollable) and `" Help ([j/k] Scroll, Esc to close) "` (scrollable).
  - Zero occurrences of `"left sidebar"` in any `HelpEntry::description`.

### 2. Responsive Ribbon Structures (`src/ui/detail_pane.rs`)

- **`RibbonStyle`** (or `highlighted: bool`):
  - `Normal` -> `theme::key_hint()`
  - `Unsaved` -> `theme::unsaved_ribbon_hint()`
- **`RibbonItem`**:
  - `key: &'static str` — Bracketed key token without trailing space (e.g., `"[p]"`, `"[Enter/i]"`, `theme::reorder_ribbon_key()`).
  - `label: &'static str` — Concise action name (e.g., `"Push"`, `"Detail"`, `"Reorder"`).
  - `style: RibbonStyle` — Visual style for the key token.
  - Display format of an item: `"{key} {label}"` with width `Span::raw(key).width() + 1 + Span::raw(label).width()`.
- **Priority Ordering by `RibbonContext`** (highest priority first; `[?] Help` is always reserved as the trailing anchor):
  1. `SelectionAndUnsaved`: `[m] Assign`, `[Esc] Clear`, `[p] Push`, `[z] Reset`, `[Enter/i] Detail`, `[o] Open`
  2. `SelectionMode`: `[m] Assign`, `[Space] Toggle`, `[Esc] Clear`, `[Enter/i] Detail`, `[o] Open`, `[q] Quit`
  3. `UnsavedOrder`: `[p] Push`, `[z] Reset`, `[Opt+↑/↓]`/`[Alt+↑/↓] Reorder`, `[Enter/i] Detail`, `[s] Sort`, `[v] Reverse`
  4. `ViewsFocused`: `[j/k] Nav`, `[Tab/Enter] Repos`, `[/] Filter`, `[r] Sync`, `[e] Export`, `[a] Account`, `[q] Quit`
  5. `ListsFocused`: `[n] New`, `[c] Edit`, `[d] Delete`, `[Tab/Enter] Repos`, `[r] Sync`, `[e] Export`, `[a] Account`, `[q] Quit`
  6. `ReposFocused { in_star_list: true }`: `[Enter/i] Detail`, `[Space] Select`, `[m] Lists`, `[Opt+↑/↓]`/`[Alt+↑/↓] Reorder`, `[s] Sort`, `[v] Reverse`, `[/] Filter`, `[o] Open`, `[e] Export`, `[r] Sync`, `[q] Quit`
  7. `ReposFocused { in_star_list: false }`: `[Enter/i] Detail`, `[Space] Select`, `[m] Lists`, `[/] Filter`, `[o] Open`, `[e] Export`, `[r] Sync`, `[a] Account`, `[q] Quit`
- **Invariants**:
  - `build_ribbon_line(ctx, max_width).width() <= usize::from(max_width)` for all `ctx` and all `max_width: u16`.
  - For `max_width >= 8`, the rendered line always ends with `[?] Help`.
  - For `max_width < 8`, the rendered line is empty (width 0).
  - Items are separated by a single space `" "` (and a 1-space leading margin when `max_width >= 9`).

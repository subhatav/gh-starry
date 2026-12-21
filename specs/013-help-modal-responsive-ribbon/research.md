# Research: Redesigned Help Modal and Responsive Bottom Keybinding Ribbon

**Feature**: `specs/013-help-modal-responsive-ribbon/spec.md`
**Date**: 2026-12-21

## Decision 1: Unicode Display Width Measurement Without New Crates

- **Decision**: Use `ratatui::text::Span::raw(s).width()` (or `Line::width()`) to measure exact terminal column widths for Help modal keybinding labels and bottom ribbon items.
- **Rationale**: `ratatui` already depends on `unicode-width` internally and exposes `.width() -> usize` on `Span` and `Line`. Using it directly avoids adding `unicode-width` to `Cargo.toml` (keeping `cargo machete` clean and honoring Constitution Principle II) while accurately measuring multi-byte Unicode glyphs such as `↑` and `↓` in `[Opt+↑/↓]`.
- **Alternatives considered**:
  - `str::len()` — Rejected: counts UTF-8 bytes, causing misalignment on `↑`/`↓` (3 bytes each, 1 display column).
  - `str::chars().count()` — Rejected: inaccurate for wide/combining Unicode characters; `Span::width()` is already available and exact.
  - Adding `unicode-width` directly to `Cargo.toml` — Rejected: unnecessary extra direct dependency.

## Decision 2: Help Modal Two-Column Layout & Wrapping Strategy

- **Decision**: Represent Help modal content as structured `HelpSection { title: &'static str, entries: &'static [HelpEntry] }` (with `HelpEntry { keys: &'static str, description: &'static str }`, or a lightweight array/slice construction for the platform-specific reorder entry). Compute `max_key_width` across all entries using `Span::raw(keys).width()`, then pad every keybinding cell to `max_key_width + 2` (2-column gutter) with a 2-space left indent. Style section headers with `theme::modal_border()`, keybindings with `theme::key_hint()`, and descriptions with default text style.
- **Rationale**: Computing `max_key_width` dynamically from the entries guarantees zero bleed between columns even when keybindings change or differ by OS (`Opt+Up / Opt+Dn` vs `Alt+Up / Alt+Dn`). Using `Paragraph::wrap(Wrap { trim: true })` alongside `compute_paragraph_modal_dims` preserves existing modal sizing and vertical scrolling behavior seamlessly.
- **Alternatives considered**:
  - `ratatui::widgets::Table` — Rejected: `Table` does not integrate with `Paragraph` line-wrapping or `compute_paragraph_modal_dims` / `lines_wrapped_height` scrolling without significant boilerplate, whereas padded `Line` spans keep scrolling and auto-sizing exact and zero-overhead.
  - Hardcoded padding widths — Rejected: brittle and caused the original alignment bug.

## Decision 3: Responsive Bottom Keybinding Ribbon Algorithm

- **Decision**: Represent each `RibbonContext`'s hints as a static priority-ordered slice of `RibbonItem { key: &'static str, label: &'static str, highlighted: bool }` (excluding the trailing `[?] Help` item, which is handled as a reserved anchor). Given `max_width: usize` (`usize::from(area.width)`):
  1. Define the leading 1-space margin (`" "`) and the reserved `[?] Help` item.
  2. If `max_width` cannot even fit `[?] Help` (with or without leading space, i.e., `max_width < help_width`), return an empty `Line::default()`.
  3. If `max_width` can fit `" [?] Help"`, reserve its width (plus separator space when preceded by other items) and greedily pack items from highest to lowest priority while `used_width + item_width + sep_width + help_total_width <= max_width`.
  4. Append `[?] Help` at the end.
  5. If `max_width` is between `"[?] Help".len()` (8) and `" [?] Help".len()` (9), render `"[?] Help"` without the leading space so it still fits cleanly without clipping.
- **Rationale**: Single-pass O(n) greedy packing with reserved trailing `[?] Help` guarantees:
  - Total rendered width NEVER exceeds `area.width`.
  - No item is EVER clipped mid-word.
  - Higher-priority context actions (e.g., `[p] Push`, `[z] Reset`, `[m] Assign`) always win over lower-priority hints.
  - `[?] Help` is always present whenever ≥ 8 columns are available.
  - Wide terminals naturally display the full priority-ordered list (including secondary hints like `[a] Account` and `[q] Quit`).
- **Alternatives considered**:
  - Truncating a flat `Line` with `...` — Rejected: still cuts off hints mid-word and hides `[?] Help`.
  - Responsive breakpoint tiers (Small/Medium/Large) — Rejected: brittle at intermediate widths (e.g., 72 vs 85 columns) and still risks clipping between tiers.

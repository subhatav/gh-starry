# Research & Codebase Audit: Help Modal & README Alignment

## Decision 1: Codebase-to-Docs Keybinding & Mouse Audit

- **Decision**: Reconcile all 5 sections and 15 rows across `src/input.rs`, `src/ui/modal/help.rs`, and `README.md`.
- **Findings**:
  1. `src/input.rs` binds `KeyCode::Left` alongside `h` (`FocusLists`) and `KeyCode::Right` alongside `l` (`FocusRepos`). Neither `README.md` nor `help.rs` mentioned `←`/`→`; both will now show `Tab, h/l, ←/→`.
  2. `help.rs` had `Sorting & Order` whereas `README.md` has `Sort & Order`. Aligned to `Sort & Order`.
  3. `help.rs` omitted the case-insensitivity note from `README.md`. Added as a concise muted intro line at the top of the Help modal.
  4. `src/ui/theme.rs::format_reorder_help_keys` returned `"Opt+Up / Opt+Dn"` / `"Alt+Up / Alt+Dn"`. Updated to `"Opt+↑/↓"` / `"Alt+↑/↓"` to match `format_reorder_ribbon_key` and FR-006.
  5. `src/input.rs` supports `j/k`, `↑/↓`, `PgUp/PgDn`, `^u/^d`, mouse wheel, `?`, `Esc`, `q`, and backdrop click in `ModalState::Help`. All remain intact.
- **Alternatives considered**: Keeping `README.md` untouched and only editing `help.rs` — rejected because `←`/`→` would remain undocumented in `README.md`, violating FR-004.

## Decision 2: Adaptive Two-Column Threshold & Hit-Map Sync

- **Decision**: Compute exact column widths dynamically from `HELP_SECTIONS` (`left_w + COL_GAP + right_w`), enable two-column layout when it fits inside the modal's available inner width (`area.width.saturating_sub(8)` or matching `compute_modal_rect` max width), and fall back to compact single-column scrollable layout on narrower viewports. Pass `area.width` into `build_help_lines(area.width, palette)` from both `render_help_modal` and `active_modal_hit_rect`.
- **Rationale**: Dynamic width calculation guarantees zero description truncation and automatically adapts if any entry text changes in the future. Sharing `build_help_lines(area.width, palette)` with `active_modal_hit_rect` prevents mouse hit-testing drift.
- **Alternatives considered**: Hardcoding a fixed column threshold like `area.width >= 110` — rejected because it could either truncate descriptions if a line grows or stay single-column unnecessarily.

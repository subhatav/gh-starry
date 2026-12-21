# Quickstart Validation Guide: Ergonomic Keybindings, Selection-Mode Ribbon, and Dynamic Modal Sizing

## Automated Verification (All 4 Constitution Quality Gates)

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo machete
```

## Key Validation Scenarios

1. **Case-Insensitive Shortcuts & Alt-Arrow Reordering**:
   - Press `Alt+Up` / `Alt+Down` in a Star List → repo moves up/down in staged order.
   - Toggle Caps Lock (or hold Shift) and test `J`/`K`, `H`/`L`, `M`, `N`, `C`, `D`, `S`, `V`, `P`, `U`, `A`, `E`, `O`, `I`, `R`, `Q` → identical behavior to lowercase.
   - Type mixed-case text in `/` filter, Create List (`n`), Rename List (`c`), Export (`e`), and Account Auth (`a`) → exact case preserved.

2. **Context-Aware Bottom Ribbon**:
   - Focus `All Stars` / `Uncategorized` → Views ribbon (no `n`/`c`/`d` list CRUD hints).
   - Focus a Star List in Lists pane → Lists ribbon (`[n] New  [c] Rename  [d] Delete ...`).
   - Focus Repos pane (clean) → Repos ribbon (`[Enter/i] Detail  [Space] Select  [m] Lists ...`).
   - Press `Space` on 1+ repos → highlighted Selection Mode ribbon (`N selected | [m] Assign to Lists [Space] Toggle [Esc] Clear`).
   - Reorder a repo with `Alt+Down` → Unsaved Order ribbon prominently surfaces `[p] Push Order` and `[u] Undo Order`.

3. **Dynamic Modal Sizing & Scrolling**:
   - Open `m` (Manage Lists) with 2 lists vs. 30 lists on a small terminal → snug fit for 2 lists, clamped + scrollable for 30 lists.
   - Open `p` (Confirm Push) with a long list name and rate-limit warning → wraps cleanly with zero clipped hints and zero excessive bottom padding.
   - Open `?` (Help) and `i` (Repo Detail) on a 60×16 terminal → scrolls smoothly with `j`/`k`, `Up`/`Down`, `PgUp`/`PgDn`.

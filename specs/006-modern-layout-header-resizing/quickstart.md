# Quickstart & Validation Guide: Modern Layout Overhaul, Top Status Header, and Responsive Resizing

**Feature**: `006-modern-layout-header-resizing`

## Automated Quality Gates (Mandatory)

Run all four constitutional quality gates after implementation:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo machete
```

## Headless Rendering & Unit Test Verification

All pure state transitions (`[` / `]` clamping, `OpenRepoDetail` / scroll / close) and pure layout helpers (`compute_sidebar_width`, `format_rate_limit`, `TestBackend` frame rendering at `120x36`, `60x16`, `59x16`, `60x15`, and `0x0`) are verified deterministically via `cargo nextest run` with `ratatui::backend::TestBackend`.

## Manual Interactive Smoke Test

1. Launch `cargo run` in a standard terminal (`>= 100x30`):
   - Verify the **Top Header Bar** displays `gh-starry · @<username>` (left), live sync/toast status (center), and Rate Limit (right).
   - Verify the **Bottom Bar** contains only keybinding hints (no status or rate limit).
   - Verify all panes and modals have **rounded borders**.
   - Verify the **Left Sidebar** is ~30% wide and split vertically into a compact **Views** box (`All Stars`, `Uncategorized`) above a scrollable **Lists** box.
2. Navigate down (`j`) from `All Stars` → `Uncategorized` → first custom list and back up (`k`) — verify seamless transition and focus highlighting.
3. Press `[` and `]` repeatedly — verify the sidebar shrinks/grows smoothly and clamps at min/max bounds.
4. Select a repository with a long description:
   - Verify the bottom detail pane wraps the description across 2–3 lines.
   - Press `Enter` (or `i`) — verify the **Repo Detail** modal opens with full description, topics, language, stars, list memberships, and URL; test `j`/`k` scrolling and `Esc`/`q` closing.
5. Shrink the terminal window below `60x16`:
   - Verify the centered **"Terminal too small"** message appears with current vs. `60x16` dimensions.
   - Resize back above `60x16` — verify the full workspace restores intact with your custom split width preserved.

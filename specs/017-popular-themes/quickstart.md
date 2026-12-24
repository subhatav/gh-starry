# Quickstart Validation: Popular Themes & Semantic Theme Tokens

**Feature**: `017-popular-themes`

## Prerequisites

- Rust toolchain (`1.88+`) with `cargo-nextest` and `cargo-machete` installed.
- On branch `feat/popular-themes`.

## Automated Verification Gates

Run all four mandatory quality gates (Constitution Principle V):

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo machete
```

## Headless Theme & Token Verification

1. **Default startup theme**: Verify `AppState::default().theme == ThemeId::default()` (`GitHub Dark`).
2. **Exhaustive palette resolution**: Verify all 4 `ThemeId::ALL` variants resolve to distinct `ThemePalette` instances with non-degenerate foreground/background contrast.
3. **2D Theme Picker state machine**:
   - `OpenThemePicker` captures `previous` theme.
   - `↑`/`↓` (`j`/`k`) wraps through `GitHub → GruvBox` and updates `state.theme` live.
   - `←`/`→` (`h`/`l`) toggles `Dark ↔ Light` and updates `state.theme` live.
   - `Enter` keeps the previewed theme and closes the modal.
   - `Esc` reverts `state.theme` to `previous` and closes the modal.
4. **Zero hardcoded colors in views**: Verify `rg 'Color::' src/ui/` matches only `src/ui/theme.rs`.

## Interactive TUI Smoke Check

1. Launch `cargo run` — confirm the interface renders in **GitHub Dark**.
2. Press `t` — confirm the Theme Picker modal opens showing `GitHub` and `GruvBox` rows with `Dark` / `Light` columns.
3. Press `↓` and `→` — confirm the background TUI updates live to **GruvBox Light**.
4. Press `Esc` — confirm the TUI reverts cleanly to **GitHub Dark**.
5. Press `t`, navigate to **GruvBox Dark**, press `Enter` — confirm **GruvBox Dark** stays active across panes, details, help modal (`?`), and small-terminal fallback.
6. Quit and relaunch — confirm startup resets to **GitHub Dark** (zero disk writes).

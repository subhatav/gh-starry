# Quickstart Validation: TUI Export, Fuzzy Filter, and Polish

**Feature**: `004-export-filter-polish` | **Date**: 2026-12-20

## 1. Run Mandatory Quality Gates (Offline, No Terminal Required)

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo machete
```

**Expected**: All four commands exit `0` with zero warnings and zero unused dependencies.

## 2. End-to-End TUI Verification (`cargo run`)

1. **Fuzzy Filter (`/`)**: Press `/`, type a partial name, topic, or language -> repos filter live;
   press `Enter` to navigate filtered results; press `Esc` to clear.
2. **Export (`e`)**: Press `e`, toggle scope (`Current View` / `All Lists`) and format (`Markdown` /
   `JSON`), edit output path, press `Enter` -> file is written and success toast shows path.
3. **Open in Browser (`o`)**: Select a repo, press `o` -> opens in default browser without
   disrupting TUI.
4. **Help (`?`)**: Press `?` -> centered Help overlay lists all keybindings; press `?` or `Esc` to
   close.

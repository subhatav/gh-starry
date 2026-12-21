# Quickstart Validation: Star List CRUD and Multi-List Repo Organization

**Feature**: `002-list-crud-organization` | **Date**: 2026-12-20

## 1. Run Mandatory Quality Gates (Offline, No Terminal Required)

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo machete
```

**Expected**: All four commands exit `0` with zero warnings and zero unused dependencies.

## 2. End-to-End TUI Verification (`cargo run`)

1. **Star List CRUD (Lists pane)**:
   - Press `n`, enter a new list name (e.g., `gh-starry-test`), press `Enter` -> list appears in
     sidebar with success toast.
   - Select `gh-starry-test`, press `R`, rename to `gh-starry-renamed`, press `Enter` -> sidebar
     updates with success toast.
   - Select `All Stars` or `Uncategorized`, press `R` or `D` -> blocked with info/error toast.
   - Select `gh-starry-renamed`, press `D`, confirm -> list removed from sidebar without unstarring
     any repos.
2. **Single-Repo Manage Lists (`m`)**:
   - Focus Repos pane (`Tab` or `l`), select a repo, press `m`, toggle one or more lists with
     `Space`, press `Enter` -> memberships update in detail bar and sidebar counts.
3. **Batch Multi-Select (`Space` + `m`)**:
   - In Repos pane, press `Space` on 2+ repos, press `m`, verify tri-state checkboxes, toggle a
     list, press `Enter` -> all selected repos update, multi-select clears, summary toast appears.

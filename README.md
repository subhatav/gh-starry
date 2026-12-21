# gh-starry

[![CI](https://github.com/subhatav/gh-starry/actions/workflows/ci.yml/badge.svg)](https://github.com/subhatav/gh-starry/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/subhatav/gh-starry?include_prereleases)](https://github.com/subhatav/gh-starry/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![MSRV: 1.88+](https://img.shields.io/badge/rustc-1.88%2B-orange.svg)](Cargo.toml)

A fast, lean Rust TUI for organizing, sorting, and reordering GitHub Star Lists directly on GitHub.com. Zero local database — GitHub is the single source of truth.

## Features

- **Two-Pane Vim Browser**: Browse `All Stars`, `Uncategorized`, and all your GitHub Star Lists with keyboard-first navigation.
- **Star List CRUD & Batch Organization**: Create (`n`), rename (`R`), and delete (`D`) Star Lists, and assign single or multi-selected (`Space`) repositories across multiple lists (`m`) with tri-state checkboxes.
- **Sort & Reorder Directly on GitHub.com**: Sort dynamically by Stars, Updated, Name, Language, or Starred Date (`s`), reverse (`S`), or manually reorder (`J`/`K`) with undo (`u`), then push the exact order to GitHub.com (`P`) with a live progress bar.
- **Live Fuzzy Filter & In-TUI Export**: Filter instantaneously across repo names, descriptions, topics, and languages (`/`), and export the current list or all lists to Markdown (awesome-list format) or JSON (`e`).
- **Multi-Account Token Switcher**: Onboard interactively when no token is configured, or hot-swap GitHub accounts on the fly (`A`) with tokens kept strictly in memory.

## Installation

Requires Rust 1.88+ (2024 edition):

```sh
git clone https://github.com/subhatav/gh-starry.git
cd gh-starry
cargo build --release
./target/release/gh-starry
```

## Authentication

`gh-starry` resolves credentials in order:

1. `GITHUB_TOKEN` environment variable
2. `GH_TOKEN` environment variable
3. GitHub CLI (`gh auth token`)
4. **In-App Onboarding Modal**: If no token is found on startup, `gh-starry` opens a masked token prompt where you can paste a Personal Access Token (needs `user` scope).

Press **`A`** at any time inside the TUI to switch GitHub accounts. Tokens are held **strictly in memory** and are never written to disk or logs.

## Keybindings

| Key | Action |
|---|---|
| `j` / `k` or `↓` / `↑` | Navigate lists or repositories |
| `Tab` / `h` / `l` | Switch focus between Lists and Repositories panes |
| `r` | Refresh all stars and lists from GitHub |
| `n` / `R` / `D` | Create / Rename / Delete Star List (Lists pane) |
| `Space` | Toggle multi-select on repository (Repos pane) |
| `m` | Manage Star Lists for selected repository(ies) |
| `s` / `S` | Open sort picker / Reverse current list order |
| `J` / `K` | Move repository down / up in staged list order |
| `u` | Undo staged order changes for the active list |
| `P` | Push staged order to GitHub.com (with confirmation) |
| `/` | Live fuzzy filter (name, description, topics, language) |
| `e` | Export current list or all lists to Markdown or JSON |
| `o` | Open selected repository in your default browser |
| `A` | Switch GitHub account / token |
| `?` | Toggle Help overlay |
| `q` | Quit (warns if there are unpushed order changes) |

## How GitHub Star List Reordering Works

GitHub's GraphQL API does not expose an explicit `position` field for Star Lists; instead, a list's display order is determined by the order items were added (FIFO). When you press `P`, `gh-starry` runs an O(N) **Minimal-Diff Reorder Planner** to compute the smallest subset of repositories that need to be removed and re-added to achieve your target order — strictly preserving every other Star List each repository belongs to — and executes the mutations sequentially with safe pacing (`250ms`), a pre-flight API call count, and a live progress bar.

## License

[MIT](LICENSE)

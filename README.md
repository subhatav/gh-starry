# gh-starry

[![CI](https://github.com/subhatav/gh-starry/actions/workflows/ci.yml/badge.svg)](https://github.com/subhatav/gh-starry/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/subhatav/gh-starry?include_prereleases)](https://github.com/subhatav/gh-starry/releases)
[![CodeQL](https://img.shields.io/badge/CodeQL-enabled-brightgreen.svg)](https://github.com/subhatav/gh-starry/security/code-scanning)
[![Ratatui](https://img.shields.io/badge/built%20with-Ratatui-000000.svg)](https://ratatui.rs)
[![MSRV: 1.88+](https://img.shields.io/badge/rustc-1.88%2B-orange.svg)](Cargo.toml)

A fast, lean Rust TUI for organizing, sorting, and reordering GitHub Star Lists directly on GitHub.com.

## Features

- **Modern Responsive Layout**: Top status header with `@username`, active mode pills, and responsive rate-limit display above a resizable split of sidebar.
- **Instant Launch & Dynamic Pagination**: Renders immediately with animated live sync counts and viewport-aware pagination indicators across both panes.
- **Full Star List Management**: Create, edit (name, description, and visibility), and delete Star Lists, or batch-assign multi-selected repositories with tri-state checkboxes.
- **Sort & Reorder on GitHub.com**: Sort/reverse by Stars, Updated, Name, Language, or Starred Date, or manually reorder with reset, then push the minimal diff with a live progress bar.
- **Resizable Repo Detail Modal**: Inspect full wrapped descriptions, styled metadata badges (stars, language, topics, lists), and URLs in a scrollable, resizable modal.
- **Live Fuzzy Filter & In-TUI Export**: Filter instantaneously across names, descriptions, topics, and languages, and export to Markdown (awesome-list) or JSON.
- **In-Memory Multi-Account Switcher**: Onboard interactively or hot-swap GitHub tokens on the fly without ever writing credentials to disk. No saving at all.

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
4. **In-App Onboarding**: Prompts for a masked GitHub PAT (`user` scope) on startup if no token is found.

Press **`a`** at any time inside the TUI to switch GitHub accounts. Tokens are held **strictly in memory** and are never written to disk or logs.

## Keybindings

All single-letter shortcuts are **case-insensitive** in normal mode and non-text modals.

### Navigation & Layout

| Key | Action |
|---|---|
| `j` / `k` or `↓` / `↑` | Navigate views, lists, or repositories |
| `PgUp` / `PgDn` or `Ctrl+u` / `Ctrl+d` | Jump up / down one visible page (panes & scrollable modals) |
| `Tab` or `h` / `l` or `←` / `→` | Switch focus between Sidebar and Repositories |
| `[` / `]` | Shrink / widen left sidebar split |
| `Enter` / `i` | Open Repo Detail modal (`+`/`-` resize, `0` reset, `j`/`k` scroll) |
| `/` | Live fuzzy filter (name, description, topics, language) |
| `Esc` | Clear active filter or multi-selection |

### Organizing Star Lists

| Key | Action |
|---|---|
| `n` / `c` / `d` | Create / Edit (name, description, privacy) / Delete Star List (Lists pane) |
| `Space` | Toggle multi-select on repositories (Repos pane) |
| `m` | Manage Star Lists for selected repository(ies) |

### Sorting & Reordering

| Key | Action |
|---|---|
| `s` / `v` | Open sort picker / Reverse current list order (staged) |
| `Opt+↑` / `Opt+↓` *(macOS)* · `Alt+↑` / `Alt+↓` | Move repository up / down in staged list order |
| `z` | Reset staged order changes for the active list |
| `p` | Push staged order to GitHub.com (with confirmation & progress bar) |

### Account & Utilities

| Key | Action |
|---|---|
| `a` | Switch GitHub account / token (in-memory) |
| `e` | Export current view or all lists to Markdown or JSON |
| `o` | Open selected repository in your default browser |
| `r` | Refresh all stars and lists from GitHub |
| `?` | Toggle scrollable Help overlay |
| `q` | Quit (warns if there are unpushed order changes) |

## How It Works

GitHub's GraphQL API does not expose an explicit `position` field for Star Lists; instead, a list's display order is determined by the order items were added (FIFO). When you press `p`, `gh-starry` runs an O(N) **Minimal-Diff Reorder Planner** to compute the smallest subset of repositories that need to be removed and re-added to achieve your target order — strictly preserving every other Star List each repository belongs to — and executes the mutations sequentially with safe pacing (`250ms`), a pre-flight API call count, and a live progress bar.

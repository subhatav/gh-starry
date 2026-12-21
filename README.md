# gh-starry

[![CI](https://github.com/subhatav/gh-starry/actions/workflows/ci.yml/badge.svg)](https://github.com/subhatav/gh-starry/actions/workflows/ci.yml)
[![CodeQL](https://img.shields.io/badge/CodeQL-enabled-brightgreen.svg)](https://github.com/subhatav/gh-starry/security/code-scanning)
[![Release](https://img.shields.io/github/v/release/subhatav/gh-starry?include_prereleases)](https://github.com/subhatav/gh-starry/releases)
[![Ratatui](https://img.shields.io/badge/built%20with-Ratatui-000000.svg)](https://ratatui.rs)
[![MSRV: 1.88+](https://img.shields.io/badge/rustc-1.88%2B-orange.svg)](Cargo.toml)

A fast, lean Rust TUI for organizing, sorting, and reordering GitHub Star Lists directly on GitHub.com.

## Features

- **Responsive TUI Layout**: Resizable sidebar split with a top status header (name, mode pills, rate limit) and a width-aware bottom keybinding ribbon.
- **Instant Launch & Live Sync**: Opens immediately with animated sync progress, unified semantic status messages, and dynamic viewport pagination.
- **Unified Star List Forms**: Create and edit Star Lists (name, description, and public/private visibility) in one consistent modal form.
- **Batch List Assignment**: Multi-select repositories with `Space` and update Star List memberships in bulk using tri-state checkboxes.
- **Explicit Sorting & Reversing**: Always-visible active order indicator with sorting by Stars, Updated, Name, Language, or Starred Date.
- **Manual Reorder & Minimal-Diff Push**: Stage repository moves locally, reset anytime with `z`, and push only the minimal diff with a live progress bar.
- **List & Repo Detail Modals**: Inspect full descriptions, privacy/metadata badges, and URLs in scrollable, interactively resizable modals.
- **Live Fuzzy Filter**: Narrow down repositories instantaneously across names, descriptions, topics, and languages.
- **In-TUI Export**: Export the active view or all Star Lists to a Markdown awesome-list or formatted JSON without leaving the terminal.
- **In-Memory Multi-Account Switcher**: Onboard interactively or hot-swap GitHub tokens on the fly — credentials are never written to disk.

## Installation

### Option 1: Pre-built Binaries (Recommended)

1. Download your platform archive from [GitHub Releases](https://github.com/subhatav/gh-starry/releases):
   - **macOS (Apple Silicon)**: `gh-starry-v*-aarch64-apple-darwin.tar.gz`
   - **macOS (Intel)**: `gh-starry-v*-x86_64-apple-darwin.tar.gz`
   - **Windows (x86_64)**: `gh-starry-v*-x86_64-pc-windows-msvc.zip`
2. Extract `gh-starry` (or `gh-starry.exe`) into a directory on your OS `PATH`.
3. Run it from any terminal:

```sh
gh-starry
# or via GitHub CLI (auto-discovers `gh-*` binaries on PATH):
gh starry
```

### Option 2: Build from Source

Requires Rust 1.88+ (2024 edition):

```sh
git clone https://github.com/subhatav/gh-starry.git
cd gh-starry
cargo build --release
```

Run `./target/release/gh-starry`, or install it to your Cargo `PATH`:

```sh
cargo install --path .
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
| `[` / `]` | Shrink / widen sidebar split |
| `Enter` / `i` | Open List or Repo Details (`[`/`]` width, `-`/`+` height, `0` reset, `j`/`k` scroll) |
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
| `Opt+↑` / `Opt+↓` · `Alt+↑` / `Alt+↓` | Move repository up / down in staged list order |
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

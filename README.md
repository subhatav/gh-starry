# gh-starry

[![CI](https://github.com/subhatav/gh-starry/actions/workflows/ci.yml/badge.svg)](https://github.com/subhatav/gh-starry/actions/workflows/ci.yml)
[![CodeQL](https://img.shields.io/badge/CodeQL-enabled-brightgreen.svg)](https://github.com/subhatav/gh-starry/security/code-scanning)
[![Release](https://img.shields.io/github/v/release/subhatav/gh-starry?include_prereleases)](https://github.com/subhatav/gh-starry/releases)
[![crates.io](https://img.shields.io/crates/v/gh-starry.svg)](https://crates.io/crates/gh-starry)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Ratatui](https://img.shields.io/badge/built%20with-Ratatui-000000.svg)](https://ratatui.rs)
[![MSRV: 1.88+](https://img.shields.io/badge/rustc-1.88%2B-orange.svg)](Cargo.toml)

A fast, lean Rust TUI for organizing, sorting, and reordering GitHub Star Lists directly on GitHub.com.

![gh-starry demo](assets/demo.gif)

## Features

- **Responsive TUI Layout**: Resizable sidebar and bottom Details pane with a width-aware footer ribbon.
- **Alive Status Bar**: Shimmering brand star, real-time sync/push pills, and a calm breathing Ready state.
- **Dark & Light Themes**: Built-in GitHub and GruvBox Dark/Light palettes with live preview and persistence.
- **Keyboard-First + Mouse**: Full keyboard control paired with intuitive click-to-focus and wheel scroll.
- **Unified Star List Forms**: Create and edit Star Lists (name, description, privacy) in one clean modal.
- **Batch List Assignment**: Multi-select repos with `Space` and bulk-edit lists via tri-state checkboxes.
- **Explicit Sort & Reverse**: Sort by Stars, Updated, Name, Language, or Starred Date with an order badge.
- **Minimal-Diff Push**: Stage manual reorders locally, reset anytime with `z`, and push only the minimal diff.
- **Details & Fuzzy Filter**: Inspect full repo/list metadata (including topics) and filter live across all fields.
- **Export & Multi-Account**: Export to Markdown or JSON and hot-swap GitHub tokens strictly in memory.

## Installation

### Prerequisites

- **GitHub Auth**: Personal Access Token (`user` scope) or authenticated [`gh` CLI](https://cli.github.com/).
- **Terminal**: Modern TrueColor + UTF-8 terminal (iTerm2, Ghostty, WezTerm, Terminal).
- **Source Builds** *(optional)*:
  - [`rustup`](https://rustup.rs/) with Rust **1.88+** stable (`rustup toolchain install stable`).
  - `cargo` and a C linker (Xcode CLT on macOS, MSVC Build Tools on Windows).

### Option 1: Pre-built Binaries (Recommended)

1. Download your platform archive from [GitHub Releases](https://github.com/subhatav/gh-starry/releases):
   - **Windows (x86_64)**: `gh-starry-v*-x86_64-pc-windows-msvc.zip`
   - **macOS (Silicon)**: `gh-starry-v*-aarch64-apple-darwin.tar.gz`
   - **macOS (Intel)**: `gh-starry-v*-x86_64-apple-darwin.tar.gz`
2. Extract `gh-starry` (or `gh-starry.exe`) into a directory on your OS `PATH`.
3. Run it from any terminal:

```sh
gh-starry
# or via GitHub CLI (auto-discovers `gh-*` binaries on PATH):
gh starry
```

### Option 2: Install from crates.io

Requires Rust 1.88+ (2024 edition):

```sh
cargo install gh-starry --locked
```

### Option 3: Build from Source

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

## CLI Usage

Running without any argument launches the TUI. Utility flags and subcommands exit without entering the TUI:

| Command | Description |
|---|---|
| `gh-starry` | Launch the interactive TUI |
| `gh-starry help` · `-h` · `--help` | Show CLI usage (`gh-starry update --help` for update help) |
| `gh-starry version` · `-v` · `-V` · `--version` | Print installed version |
| `gh-starry update` · `-u` · `--update` | Check GitHub Releases and print the native upgrade command |

## Authentication

`gh-starry` resolves credentials in order:

1. `GITHUB_TOKEN` or `GH_TOKEN` environment variable
2. The active session in GitHub CLI (`gh auth token`)
3. In-app masked PAT prompt (`user` scope) if none found

Press **`a`** anytime to hot-swap accounts — tokens stay **strictly in memory**, never written to disk.

## Keybindings

All single-letter shortcuts are **case-insensitive** in normal mode and non-text modals.

| Section | Keys | Action |
|---|---|---|
| **Navigation** | `Enter` / `i` | View list / repo details |
| | `j`/`k`, `↑`/`↓` | Move selection up / down |
| | `Tab`, `h`/`l`, `←`/`→` | Switch focus (lists / repos) |
| | `PgUp`/`Dn`, `^u`/`^d` | Jump one visible page |
| | `/` · `Esc` | Fuzzy filter · clear / close |
| | `[` / `]` · `{` / `}` · `\|` | Resize: sidebar · details · reset |
| **Star Lists** | `n` / `c` / `d` | Create / edit / delete list (lists pane) |
| | `Space` / `m` | Multi-select repos / manage lists modal |
| **Sort & Order** | `s` / `v` | Sort picker / reverse order (staged) |
| | `Opt`/`Alt` + `↑`/`↓` | Move repo up / down (staged) |
| | `z` / `p` | Reset order / push order to GitHub |
| **Utilities** | `e` / `o` / `r` | Export / open in browser / sync |
| | `a` / `t` | Switch account / theme picker |
| | `?` / `q` | Help / quit (`Ctrl+C` force-quits) |
| **Mouse** | `Click` · `Wheel` | Focus & select rows · scrolling |
| | `Shift`/`Opt` + Drag | Native terminal text selection |

## How It Works

GitHub's GraphQL API does not expose an explicit `position` field for Star Lists; instead, a list's display order is determined by the order items were added (FIFO). When you press `p`, `gh-starry` runs an O(N) **Minimal-Diff Reorder Planner** to compute the smallest subset of repositories that need to be removed and re-added to achieve your target order — strictly preserving every other Star List each repository belongs to — and executes the mutations sequentially with safe pacing (`250ms`), a pre-flight API call count, and a live progress bar.

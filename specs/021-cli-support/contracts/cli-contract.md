# CLI Contract: `gh-starry`

**Feature**: `021-cli-support`

## Invocation Matrix

| Arguments | Stdout | Stderr | Exit Code | Enters TUI? | Requires Auth/TTY? |
|-----------|--------|--------|-----------|-------------|---------------------|
| *(none)* | *(TUI)* | *(errors only)* | `0` (normal quit) | Yes | Yes (TTY) |
| `help`, `-h`, `--help` | Top-level usage text | *(empty)* | `0` | No | No |
| `update -h`, `update --help`, `-u -h`, `--update --help` | Update command usage text | *(empty)* | `0` | No | No |
| `version`, `-v`, `-V`, `--version` | `gh-starry <CARGO_PKG_VERSION>\n` | *(empty)* | `0` | No | No |
| `update`, `-u`, `--update` (up to date) | Up-to-date message | *(empty)* | `0` | No | No (network only) |
| `update`, `-u`, `--update` (newer release) | Current/latest versions + install-method-specific upgrade command or URL | *(empty)* | `0` | No | No (network only) |
| `update`, `-u`, `--update` (network/API error) | *(empty)* | Concise error message | Non-zero (`1`) | No | No |
| Any unknown flag/subcommand or extra args | *(empty)* | Error message + `Run 'gh-starry --help' for usage.` | Non-zero (`2`) | No | No |

## Output Formats

### `--version` / `-V` / `-v` / `version`

```text
gh-starry 0.4.0
```

### `--help` / `-h` / `help`

```text
gh-starry 0.4.0
A fast and lean TUI in Rust for organizing GitHub Star lists.

USAGE:
    gh-starry [COMMAND | OPTIONS]

Run with no arguments to launch the interactive TUI.

COMMANDS:
    help       Print this help message
    version    Print version information
    update     Check for a newer release and show upgrade instructions

OPTIONS:
    -h, --help       Print this help message
    -v, -V, --version  Print version information
    -u, --update     Check for a newer release and show upgrade instructions
```

### `update` (Up to Date)

```text
gh-starry 0.4.0 is up to date (latest: v0.4.0).
```

### `update` (Update Available — Package Manager)

```text
A new version of gh-starry is available: 0.4.0 -> 0.5.0
Detected installation: Homebrew
Upgrade with:
  brew upgrade gh-starry
Release notes: https://github.com/subhatav/gh-starry/releases/tag/v0.5.0
```

### `update` (Update Available — Standalone)

```text
A new version of gh-starry is available: 0.4.0 -> 0.5.0
Download the latest release:
  https://github.com/subhatav/gh-starry/releases/tag/v0.5.0
```

# Quickstart & Validation Guide: Basic CLI Support

**Feature**: `021-cli-support`

## Prerequisites

- Rust toolchain (`rust-version = "1.88"`, edition 2024)
- `cargo nextest` and `cargo machete` installed

## Build & Quality Gates

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo machete
```

## End-to-End CLI Smoke Checks

```sh
# Build binary
cargo build

# 1. Help variants (exit 0, non-TTY safe, no auth needed)
./target/debug/gh-starry --help
./target/debug/gh-starry -h
./target/debug/gh-starry help
./target/debug/gh-starry update --help

# 2. Version variants (exit 0, prints "gh-starry <version>")
./target/debug/gh-starry --version
./target/debug/gh-starry -V
./target/debug/gh-starry -v
./target/debug/gh-starry version

# 3. Invalid arguments (exit non-zero, prints hint to stderr, does NOT enter TUI)
./target/debug/gh-starry --unknown
./target/debug/gh-starry foo
./target/debug/gh-starry update --unknown

# 4. Update check (queries GitHub Releases, prints up-to-date or upgrade command)
./target/debug/gh-starry update
./target/debug/gh-starry -u
./target/debug/gh-starry --update
```

## Expected Outcomes

- All help and version invocations exit `0` in <100ms without entering raw mode or requiring `GITHUB_TOKEN`.
- All invalid invocations exit non-zero (`2`) with a concise stderr message and `--help` hint.
- `update` never modifies any binary on disk and prints the appropriate upgrade command for the detected installation method.
- Running `./target/debug/gh-starry` with no arguments launches the TUI identically to before.

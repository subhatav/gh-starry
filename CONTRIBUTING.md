# Contributing to gh-starry

Thank you for your interest in contributing to **gh-starry**! We welcome bug reports, feature suggestions, documentation improvements, and pull requests.

Please review our [Code of Conduct](CODE_OF_CONDUCT.md) before participating.

## Getting Started

### Prerequisites

- **Rust 1.88+** (2024 edition) via [`rustup`](https://rustup.rs/)
- `cargo` (bundled with `rustup`) and a standard C linker
- Optional recommended tools:
  - [`cargo-nextest`](https://nexte.st/) for fast test runs
  - [`cargo-machete`](https://github.com/bnjbvr/cargo-machete) for unused dependency checks

### Local Setup

```sh
git clone https://github.com/subhatav/gh-starry.git
cd gh-starry
cargo build
cargo nextest run
```

## Architecture & Coding Guidelines

- **Elm-style TEA architecture**: `State -> Action -> pure update() -> view()`. Keep `update()` pure and side effects isolated in `src/main.rs` / `src/github/`.
- **Panic-free Rust**: Never use `.unwrap()` or `.expect()` in non-test code.
- **Lean TUI render loop**: Avoid unnecessary `.clone()` calls or per-frame heap allocations inside `src/ui/`.
- **Minimal dependencies**: Do not add new crates to `Cargo.toml` unless strictly justified.
- **In-memory credentials**: Never write GitHub tokens to disk or logs.

## Pull Request Workflow

1. Fork the repository and create a clean branch from `main` using a descriptive prefix (`feat/`, `fix/`, `refactor/`, `docs/`, `chore/`).
2. Write **all-lowercase Conventional Commits** (e.g., `feat(tui): add new theme`, `fix(github): handle empty list`).
3. Add or update unit tests in `#[cfg(test)] mod tests` for your changes.
4. Run all quality gates before opening a PR:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo machete
```

5. Open a Pull Request with a clear summary and test plan.

## Reporting Bugs & Requesting Features

- Search existing [GitHub Issues](https://github.com/subhatav/gh-starry/issues) first to avoid duplicates.
- For bugs, include your OS, terminal emulator, `gh-starry` version, and reproduction steps.
- For security vulnerabilities, please report them privately via GitHub Security Advisories rather than opening a public issue.

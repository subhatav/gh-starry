# Implementation Plan: Basic CLI Support (Help, Version, Update)

**Branch**: `feat/cli-support` | **Date**: 2026-12-24 | **Spec**: [spec.md](spec.md)  
**Input**: Feature specification from `/specs/021-cli-support/spec.md`

## Summary

Add lean, zero-dependency CLI argument handling to `gh-starry` so that running with no arguments continues to launch the interactive TUI unchanged, while `help`/`-h`/`--help`, `version`/`-v`/`-V`/`--version`, and `update`/`-u`/`--update` (plus `update -h`/`--help`) execute cleanly without entering terminal raw mode or requiring GitHub authentication. `gh-starry update` uses an install-method-aware check-and-guide model (reusing `reqwest` + `serde_json`) that detects Homebrew, Scoop, Cargo, `gh` CLI extension, or standalone installations and prints the exact native upgrade command or release URL without modifying binaries on disk.

## Technical Context

**Language/Version**: Rust (edition 2024, MSRV 1.88)  
**Primary Dependencies**: Existing `anyhow`, `thiserror`, `reqwest` (`rustls-tls`, `json`), `serde`, `serde_json`, `tokio` — **zero new crates added**  
**Storage**: None (stateless; GitHub remains single source of truth)  
**Testing**: `cargo nextest run` (unit tests for arg parsing, semver comparison, install-method detection, output formatting + integration tests spawning the compiled binary)  
**Target Platform**: macOS, Linux, Windows (Homebrew, Scoop, Cargo, `gh` extension, standalone GitHub Releases)  
**Project Type**: Single Rust binary + library crate (`src/lib.rs`, `src/main.rs`)  
**Performance Goals**: `< 100ms` for help/version/invalid-arg exits; 10s HTTP timeout for `update`  
**Constraints**: `clippy::pedantic`, `#![deny(unwrap_used, expect_used)]` in non-test code, zero unused deps (`cargo machete`), zero new dependencies  
**Scale/Scope**: ~300–400 LOC across `src/cli/` + minimal early-dispatch hook in `src/main.rs`

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Idiomatic, Panic-Free Rust | PASS | Typed `CliError` via `thiserror`, no `unwrap`/`expect` in non-test code, `clippy::pedantic` clean. |
| II. Lean Footprint & Single Source of Truth | PASS (with minor note) | Zero new dependencies, zero local state, all app workflows remain strictly inside the TUI. Minor clarification recommended for Principle II to explicitly permit non-workflow utility CLI entry points (`help`, `version`, `update`). |
| III. Elm-Style Testable Architecture (TEA) | PASS | Pure CLI parsing, semver comparison, install-method detection, and output formatting are 100% unit-testable without TTY or network, cleanly separated from `reqwest` I/O and `main.rs` dispatch. |
| IV. Safe, Transparent GitHub Mutations | PASS | `update` is strictly read-only (GET latest release, no disk or remote mutations). |
| V. Mandatory Quality Gates | PASS | Plan verifies `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete`. |

## Project Structure

### Documentation (this feature)

```text
specs/021-cli-support/
├── plan.md              # This file
├── research.md          # Phase 0 research decisions
├── data-model.md        # CLI entities & types
├── quickstart.md        # Validation commands
├── contracts/
│   └── cli-contract.md  # Exact CLI invocation & output contract
├── checklists/
│   └── requirements.md  # Spec quality checklist
└── tasks.md             # Phase 2 task breakdown
```

### Source Code (repository root)

```text
src/
├── cli/
│   ├── mod.rs           # CliCommand, CliError, parse_args(), help/version formatting
│   └── update.rs        # InstallMethod detection, SemVer comparison, GitHub release check, output formatting
├── lib.rs               # Export `pub mod cli;`
└── main.rs              # Early CLI dispatch before TUI/terminal initialization

tests/
└── cli.rs               # Integration tests invoking compiled `gh-starry` binary (help, version, invalid args)
```

**Structure Decision**: A dedicated `src/cli/` module exported from `src/lib.rs` keeps pure parsing/version/install-detection logic 100% unit-testable, while `src/main.rs` performs early dispatch before entering `TerminalGuard` or resolving GitHub auth tokens.

## Complexity Tracking

No constitution violations or new dependencies introduced.

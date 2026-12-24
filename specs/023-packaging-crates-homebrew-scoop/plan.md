# Implementation Plan: crates.io Packaging Readiness (`cargo install gh-starry`)

**Branch**: `chore/packaging-crates-homebrew-scoop` | **Date**: 2026-12-24 | **Spec**: [spec.md](./spec.md)  
**Input**: Feature specification from `specs/023-packaging-crates-homebrew-scoop/spec.md`

## Summary

Prepare `gh-starry` for `crates.io` publishing (`cargo install gh-starry --locked`) by auditing and completing `Cargo.toml` package metadata, switching from a fragile `exclude` denylist to an explicit `include` allowlist so no internal/local files leak into the `.crate` archive, adding a lightweight `cargo package --locked` guardrail step in `.github/workflows/ci.yml`, documenting `cargo install gh-starry --locked` in `README.md`, and validating cleanly with `cargo package --list` and `cargo publish --dry-run`. Homebrew and Scoop packaging are explicitly deferred (out of scope for v0.5.0).

## Technical Context

**Language/Version**: Rust 1.88+ (edition 2024)  
**Primary Dependencies**: Existing `Cargo.toml` dependencies only (zero new crates added)  
**Storage**: N/A  
**Testing**: `cargo package --list`, `cargo publish --dry-run`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`  
**Target Platform**: crates.io (`cargo install gh-starry --locked` on macOS, Linux, Windows)  
**Project Type**: Single-crate Rust CLI/TUI binary (`gh-starry`)  
**Performance Goals**: N/A (packaging & CI configuration only)  
**Constraints**: Zero Rust runtime behavior changes; actual `cargo publish` remains manual off-VPN at release time; never stage/commit `PROMPTS.md` or `SCRATCH.txt`  
**Scale/Scope**: 3 files modified (`Cargo.toml`, `.github/workflows/ci.yml`, `README.md`)

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Idiomatic, Panic-Free Rust**: PASS — No production Rust source changes; `clippy::pedantic`, `unwrap_used = "deny"`, `expect_used = "deny"` untouched.
- **II. Lean Footprint & Single Source of Truth**: PASS — Zero new dependencies; `include` allowlist keeps the published `.crate` tarball minimal and lean.
- **III. Elm-Style Testable Architecture (TEA)**: PASS — No architectural changes.
- **IV. Safe, Transparent GitHub Mutations**: PASS — No GitHub API changes.
- **V. Mandatory Quality Gates (NON-NEGOTIABLE)**: PASS — All four gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) are preserved and verified.

## Project Structure

### Documentation (this feature)

```text
specs/023-packaging-crates-homebrew-scoop/
├── spec.md
├── plan.md
├── research.md
├── quickstart.md
├── checklists/
│   └── requirements.md
└── tasks.md
```

### Repository Files Touched

```text
Cargo.toml                    # Metadata audit (homepage, keywords) + explicit include allowlist
.github/workflows/ci.yml      # Lightweight `cargo package --locked` check in quality job
README.md                     # Document `cargo install gh-starry --locked` in Installation section
```

**Structure Decision**: Minimal 3-file change. No Rust source files, no new scripts, and no Homebrew/Scoop files (explicitly deferred).

## Complexity Tracking

No constitution violations or complexity justifications required.

# Research: crates.io Packaging Readiness (`cargo install gh-starry`)

**Feature**: `specs/023-packaging-crates-homebrew-scoop`  
**Date**: 2026-12-24

## 1. Crate Tarball Contents (`include` vs `exclude`)

- **Decision**: Replace `exclude = ["/.github/", "/specs/", "/AGENTS.md", "/deny.toml", "/tests/"]` in `Cargo.toml` with an explicit allowlist:
  `include = ["/src/**", "/Cargo.toml", "/Cargo.lock", "/README.md", "/LICENSE"]`.
- **Rationale**: Running `cargo package --list --allow-dirty` against the current `Cargo.toml` revealed that `.gitignore`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `PROMPTS.md`, `SCRATCH.txt`, and `SECURITY.md` are currently bundled into the `.crate` archive. An explicit `include` allowlist guarantees that neither current nor future local/internal files (`.specify/`, `.code-review-graph/`, `PROMPTS.md`, `SCRATCH.txt`, etc.) can ever leak into a published crate.
- **Alternatives considered**: Expanding `exclude` — rejected because denylists are fragile and require manual updates whenever new repo-root or local files appear.

## 2. `Cargo.toml` Metadata Audit

- **Decision**: Add `homepage = "https://github.com/subhatav/gh-starry"` and update `keywords` to `["github", "stars", "tui", "cli", "ratatui"]` (5 keywords max per crates.io rules; replacing redundant `"rust"` with `"cli"` and `"ratatui"`). Keep `categories = ["command-line-utilities"]`, `license = "MIT"`, `readme = "README.md"`, `rust-version = "1.88"`, and `edition = "2024"`.
- **Rationale**: Satisfies all crates.io recommended metadata fields and maximizes crate discoverability without changing crate identity or dependencies.
- **Alternatives considered**: Leaving `homepage` unset — rejected because crates.io displays a dedicated Homepage link and FR-001 requires complete metadata.

## 3. CI Packaging Guardrail

- **Decision**: Add a `Package check` step (`cargo package --locked`) to the `quality` job in `.github/workflows/ci.yml` gated to `runner.os == 'macOS'` (single OS is sufficient to verify the `.crate` tarball builds cleanly without duplicating work on Windows).
- **Rationale**: `cargo package --locked` verifies both the `include` rules and that the packaged tarball compiles cleanly offline from the lockfile, with zero crates.io tokens or publish side effects. Actual `cargo publish` remains a manual off-VPN step at release time.
- **Alternatives considered**: Running `cargo publish --dry-run` in CI — `cargo package --locked` performs the exact same tarball build and verification without contacting the crates.io index/API.

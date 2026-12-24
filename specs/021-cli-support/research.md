# Research: Basic CLI Support (Help, Version, Update)

**Feature**: `021-cli-support`  
**Date**: 2026-12-24

## 1. CLI Argument Parsing: Zero-Dependency Parser vs. `clap` / `lexopt`

- **Decision**: Implement a tiny, zero-dependency, pure argument parser in `src/cli/mod.rs` (`parse_args<I, S>(args: I) -> Result<CliCommand, CliError>`).
- **Rationale**:
  - The finalized CLI surface is strictly bounded and tiny: zero args (TUI), `help`/`-h`/`--help` (and `update -h`/`--help`), `version`/`-v`/`-V`/`--version`, and `update`/`-u`/`--update`.
  - Adding `clap` (especially with `derive`) pulls in ~15–25 transitive crates, slows clean builds, and adds ~300–500 KB to the release binary (`opt-level = "s"`, `lto = true`, `strip = true`).
  - A pure hand-written parser is ~40 lines of idiomatic, panic-free Rust, adds **zero** new dependencies (preserving Constitution Principle II), and is 100% unit-testable without spawning processes.
- **Alternatives considered**:
  - `clap` (`derive` or builder): Overkill for 3 utility commands with no complex option parsing or shell completions.
  - `lexopt` / `pico-args`: Lightweight, but still an unnecessary external dependency when exact-match dispatch over 0–2 tokens is simpler, clearer, and has zero supply-chain surface.

## 2. Install-Method Detection for `gh-starry update`

- **Decision**: Detect `InstallMethod` from both the raw `std::env::current_exe()` path and its `std::fs::canonicalize()` target (pure helper `detect_install_method(exe_path: &Path, canonical_path: Option<&Path>) -> InstallMethod`).
- **Rationale**:
  - Checking both raw and canonicalized paths handles symlinks cleanly:
    - **Homebrew**: path contains `/Cellar/gh-starry/` or `/homebrew/` or `/linuxbrew/` → suggest `brew upgrade gh-starry`.
    - **Scoop**: path contains `/scoop/apps/gh-starry/` or `\scoop\apps\gh-starry\` or `/scoop/shims/` → suggest `scoop update gh-starry`.
    - **GitHub CLI extension (`gh`)**: path contains `/gh/extensions/gh-starry` or `\gh\extensions\gh-starry` (or `GH_EXTENSION_DIR` / `gh-starry` under `extensions/gh-starry`) → suggest `gh extension upgrade starry`.
    - **Cargo (`crates.io`)**: path contains `/.cargo/bin/` or `\.cargo\bin\` → suggest `cargo install gh-starry --locked`.
    - **Standalone (fallback)**: any other path (e.g., `/usr/local/bin/gh-starry`, `~/bin/gh-starry`, or local `target/release/gh-starry`) → print the latest GitHub Release URL (`https://github.com/subhatav/gh-starry/releases/tag/<tag>`).
  - Pure path-based detection is fast, offline, cross-platform (macOS, Linux, Windows), and 100% unit-testable with synthetic paths.
- **Alternatives considered**:
  - Spawning `brew list` / `scoop list` / `cargo install --list`: Slow, noisy, and can misidentify when multiple package managers exist on the same machine.

## 3. GitHub Releases Version Check & Semantic Version Comparison

- **Decision**: Reuse existing `reqwest` (`rustls-tls`, `json`) + `serde` + `serde_json` to `GET https://api.github.com/repos/subhatav/gh-starry/releases/latest` with a short timeout (e.g., 10s) and `User-Agent: gh-starry/<version>`. Parse `tag_name` and `html_url`, and compare versions with a small pure `SemVer` parser (`parse_semver(s: &str) -> Option<SemVer>`).
- **Rationale**:
  - Zero new dependencies (reuses `reqwest` and `serde_json` already in `Cargo.toml`, automatically inheriting `HTTP_PROXY`/`HTTPS_PROXY` support).
  - Public endpoint requires no `GITHUB_TOKEN`, though unauthenticated requests are rate-limited to 60/hour per IP (sufficient for manual `update` checks; HTTP 403/429 produces a friendly error message).
  - A minimal `SemVer` struct `(major: u64, minor: u64, patch: u64, is_prerelease: bool)` handles leading `v` prefixes (`v0.5.0`), numeric ordering (`0.10.0 > 0.4.0`), and avoids falsely recommending a downgrade when running a local/dev build newer than the latest release.
- **Alternatives considered**:
  - Adding the `semver` crate: Unnecessary for comparing `X.Y.Z` release tags.
  - Scraping `github.com/subhatav/gh-starry/releases/latest` HTML redirect: Brittle compared to the stable JSON API.

## 4. Constitution Principle II Alignment

- **Decision**: Keep all application workflows (sync, organize, sort, reorder, export, account switching, themes) strictly inside the TUI, and document a minor Principle II clarification noting that non-workflow utility CLI entry points (`help`/`-h`/`--help`, `version`/`-v`/`-V`/`--version`, `update`/`-u`/`--update`) are permitted.
- **Rationale**: Preserves the core intent of Principle II (no CLI subcommands for app workflows, no CLI export flags, minimal dependencies, tiny binary) while supporting standard CLI conventions and package-manager smoke tests.

# Quickstart Validation Guide: crates.io Packaging Readiness

**Feature**: `specs/023-packaging-crates-homebrew-scoop`

## Prerequisites

- Rust 1.88+ toolchain (`cargo`, `rustfmt`, `clippy`)
- `cargo-nextest` and `cargo-machete`

## Validation Steps

1. **Inspect packaged crate contents**:
   ```sh
   cargo package --list --allow-dirty
   ```
   **Expected**: Only `src/**`, `Cargo.toml`, `Cargo.lock`, `README.md`, `LICENSE`, `.cargo_vcs_info.json`, and `Cargo.toml.orig` appear. Zero internal or local files (`PROMPTS.md`, `SCRATCH.txt`, `.gitignore`, `specs/`, `.specify/`, `.github/`, `tests/`, `AGENTS.md`, `deny.toml`, etc.).

2. **Dry-run crates.io publish**:
   ```sh
   cargo publish --dry-run --allow-dirty
   ```
   *(After committing all tracked changes on a clean working tree, run `cargo publish --dry-run` without `--allow-dirty`.)*  
   **Expected**: Exit code `0`, zero metadata warnings, and clean build of the packaged crate.

3. **Run all four mandatory quality gates**:
   ```sh
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo nextest run
   cargo machete
   ```
   **Expected**: All four commands exit `0` with zero warnings or unused dependencies.

4. **Manual Release Step (Off-VPN, at release time)**:
   ```sh
   cargo publish --locked
   ```
   *(Not executed during implementation or CI.)*

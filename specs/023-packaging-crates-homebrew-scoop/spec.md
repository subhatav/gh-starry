# Feature Specification: crates.io Packaging Readiness (`cargo install gh-starry`)

**Feature Branch**: `chore/packaging-crates-homebrew-scoop`  
**Created**: 2026-12-24  
**Status**: Clarified  
**Input**: User description: "Prepare gh-starry for crates.io publishing (`cargo install gh-starry`): audit Cargo.toml metadata, package contents/exclusions, and validate with cargo publish --dry-run (actual cargo publish will be executed manually off-VPN at release time). Skip Homebrew and Scoop packaging for now."

## Clarifications

### Session 2026-12-24

- Q: Where should the Homebrew formula (`gh-starry.rb`) and Scoop manifest (`gh-starry.json`) be hosted? → A: Ditch Homebrew and Scoop packaging support for now (YAGNI for v0.5.0); rescope strictly to `crates.io` publishing readiness (`Cargo.toml` metadata audit, package contents/allowlist audit, `cargo publish --dry-run` validation, and minimal CI packaging verification).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Install via crates.io (`cargo install gh-starry`) (Priority: P1)

Rust developers want to install `gh-starry` directly from crates.io with a single command (`cargo install gh-starry --locked`) without cloning the repository, and maintainers need confidence that the published crate has complete metadata and bundles only the files required to build and document the binary.

**Why this priority**: crates.io is the canonical distribution channel for Rust CLI/TUI tools, requires no external tap/bucket infrastructure, and is already referenced by `src/cli/update.rs` (`cargo install gh-starry --locked`).

**Independent Test**: Run `cargo package --list` and `cargo publish --dry-run` to confirm metadata completeness, strict inclusion of only release files, and a clean packaged build.

**Acceptance Scenarios**:

1. **Given** the repository at a release-ready commit, **When** a maintainer runs `cargo package --list`, **Then** the crate archive includes only `src/**`, `Cargo.toml`, `Cargo.lock`, `README.md`, `LICENSE` (plus Cargo's generated `.cargo_vcs_info.json` and `Cargo.toml.orig`), and excludes all internal, community, CI, and local-only files (such as `.github/`, `specs/`, `tests/`, `.specify/`, `.gitignore`, `AGENTS.md`, `deny.toml`, `PROMPTS.md`, `SCRATCH.txt`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `SECURITY.md`, and `.code-review-graph/`).
2. **Given** `Cargo.toml` package metadata, **When** a maintainer runs `cargo publish --dry-run`, **Then** the command succeeds with exit code 0 and zero metadata warnings (complete `name`, `version`, `edition`, `rust-version`, `license`, `description`, `readme`, `repository`, `homepage`, `keywords`, `categories`).
3. **Given** a published crate on crates.io, **When** a user runs `cargo install gh-starry --locked` and then `gh-starry --version`, **Then** the binary installs cleanly and prints the expected version string.

---

### User Story 2 - Automated Packaging Guardrail in CI (Priority: P2)

Maintainers want CI to catch accidental crate packaging regressions (such as broken `include` rules or unpackageable metadata changes) before release time without ever attempting to publish to crates.io automatically.

**Why this priority**: Actual `cargo publish` is run manually off-VPN at release time; a lightweight `cargo package --locked --no-verify` or `cargo package --list` / dry-run check in CI prevents surprises on release day.

**Independent Test**: Verify `.github/workflows/ci.yml` includes a minimal packaging check step that runs on pull requests and `main` pushes without requiring a crates.io token.

**Acceptance Scenarios**:

1. **Given** a PR modifying `Cargo.toml` or repository layout, **When** the CI `quality` job runs, **Then** the packaging verification step succeeds with zero warnings and requires no network publish credentials.

---

### User Story 3 - Clear `README.md` crates.io Install Documentation (Priority: P3)

Users visiting the repository want to see `cargo install gh-starry --locked` documented clearly alongside pre-built GitHub Release binaries and building from source.

**Why this priority**: Makes the crates.io distribution channel discoverable to Rust users while keeping `README.md` accurate (no broken or premature Homebrew/Scoop commands).

**Independent Test**: Review `README.md` Installation section to confirm `cargo install gh-starry --locked` is documented cleanly and no unreleased Homebrew/Scoop install commands are advertised.

**Acceptance Scenarios**:

1. **Given** a user reading `README.md`, **When** they check the Installation section, **Then** they see clear instructions for installing from crates.io (`cargo install gh-starry --locked`) alongside pre-built binaries and building from source.

---

### Edge Cases

- What happens if a developer has untracked or local-only files in the workspace (such as `PROMPTS.md`, `SCRATCH.txt`, `.specify/`, `.code-review-graph/`)? Using an explicit `include` allowlist in `Cargo.toml` ensures they are never bundled into the `.crate` archive even if not listed in `.gitignore`.
- What happens if `cargo publish --dry-run` is run on a dirty working tree during development? Local verification uses `cargo publish --dry-run --allow-dirty` during iteration and clean-tree `cargo publish --dry-run` once committed.
- What happens if `cargo publish` is attempted on corporate VPN where crates.io API access may be restricted? Actual `cargo publish` is explicitly a manual off-VPN release step and is never invoked by CI.

## Out of Scope (Deferred)

- **Homebrew formula / tap (`brew install`)**: Explicitly deferred for v0.5.0 (YAGNI).
- **Scoop manifest / bucket (`scoop install`)**: Explicitly deferred for v0.5.0 (YAGNI).
- **Automated `cargo publish` in GitHub Actions**: Out of scope; publishing to crates.io is executed manually off-VPN at release time.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: `Cargo.toml` MUST contain complete, valid crates.io metadata: `name`, `version`, `edition`, `rust-version`, `license`, `description`, `readme`, `repository`, `homepage`, `keywords` (up to 5 relevant slugs), and `categories` (valid crates.io category slugs).
- **FR-002**: `Cargo.toml` MUST use an explicit `include` allowlist (replacing the fragile `exclude` denylist) so `cargo package --list` includes only `/src/**`, `/Cargo.toml`, `/Cargo.lock`, `/README.md`, and `/LICENSE` (plus Cargo's auto-generated `.cargo_vcs_info.json` and `Cargo.toml.orig`).
- **FR-003**: The crate MUST pass `cargo publish --dry-run` (or `cargo publish --dry-run --allow-dirty` before commit) cleanly with exit code 0 and zero metadata warnings.
- **FR-004**: `.github/workflows/ci.yml` MUST include a minimal packaging check (`cargo package --locked`) in the `quality` job (or a single OS) to catch packaging regressions without requiring any crates.io credentials or auto-publishing.
- **FR-005**: `README.md` Installation section MUST document `cargo install gh-starry --locked` clearly and MUST NOT advertise unimplemented Homebrew or Scoop install commands.
- **FR-006**: All four mandatory Rust quality gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) MUST continue to pass with zero regressions.

### Key Entities *(include if feature involves data)*

- **Crate Manifest (`Cargo.toml`)**: Defines crates.io metadata (`homepage`, `keywords`, `categories`, etc.) and the explicit `include` allowlist controlling the `.crate` archive contents.
- **CI Workflow (`.github/workflows/ci.yml`)**: Runs the four mandatory quality gates plus the lightweight `cargo package --locked` verification step.

## Assumptions

- Actual `cargo publish` to crates.io will be executed manually by the maintainer off-VPN at release time; CI will not hold a `CARGO_REGISTRY_TOKEN`.
- `src/cli/update.rs` already supports `InstallMethod::Cargo` with upgrade guidance `cargo install gh-starry --locked`, so no Rust source code changes are required.
- `LICENSE` and `README.md` already exist at the repository root and match `Cargo.toml`'s `license = "MIT"` and `readme = "README.md"`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: `cargo package --list` lists 0 non-release files (only `src/**`, `Cargo.toml`, `Cargo.lock`, `README.md`, `LICENSE`, and Cargo's generated metadata files).
- **SC-002**: `cargo publish --dry-run` completes with exit code 0 and zero metadata warnings.
- **SC-003**: `.github/workflows/ci.yml` validates crate packaging automatically on CI without requiring publish secrets.
- **SC-004**: All 4 project quality gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) pass 100%.

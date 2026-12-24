# Tasks: crates.io Packaging Readiness (`cargo install gh-starry`)

**Input**: Design documents from `specs/023-packaging-crates-homebrew-scoop/`  
**Prerequisites**: `plan.md` (required), `spec.md` (required), `research.md`, `quickstart.md`

**Tests**: Packaging validation via `cargo package --list`, `cargo publish --dry-run`, and the 4 mandatory Rust quality gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`).

## Phase 1: Setup

- [x] T001 Baseline current crate contents with `cargo package --list --allow-dirty` to confirm leaked files (`PROMPTS.md`, `SCRATCH.txt`, `.gitignore`, community docs) in `Cargo.toml`

---

## Phase 2: User Story 1 - Install via crates.io (`cargo install gh-starry`) (Priority: P1)  MVP

**Goal**: Ensure `Cargo.toml` has complete crates.io metadata and an explicit `include` allowlist so `cargo package --list` and `cargo publish --dry-run` pass cleanly.

**Independent Test**: Run `cargo package --list --allow-dirty` and `cargo publish --dry-run --allow-dirty` and confirm exit code 0, zero metadata warnings, and zero excluded/local files in the tarball.

- [x] T002 [US1] Refine `keywords = ["github", "stars", "tui", "cli", "ratatui"]` in `Cargo.toml` (omitted `homepage` because Cargo's `cargo::redundant_homepage` lint warns when `homepage` equals `repository`)
- [x] T003 [US1] Replace `exclude = [...]` with explicit `include = ["/src/**", "/Cargo.toml", "/Cargo.lock", "/README.md", "/LICENSE"]` in `Cargo.toml`
- [x] T004 [US1] Verify crate contents with `cargo package --list --allow-dirty` and validate build/metadata with `cargo package --locked --allow-dirty --offline` against `Cargo.toml`

**Checkpoint**: User Story 1 complete — crate is cleanly packageable and passes dry-run publish validation.

---

## Phase 3: User Story 2 - Automated Packaging Guardrail in CI (Priority: P2)

**Goal**: Catch crate packaging regressions automatically on CI without requiring crates.io publish credentials.

**Independent Test**: Inspect `.github/workflows/ci.yml` to verify `cargo package --locked` runs in the `quality` job (gated to `runner.os == 'macOS'`) with no publish token.

- [x] T005 [P] [US2] Add a `Package check` step (`cargo package --locked`, `if: runner.os == 'macOS'`) to the `quality` job in `.github/workflows/ci.yml`

**Checkpoint**: User Story 2 complete — CI guards against future packaging regressions.

---

## Phase 4: User Story 3 - Clear `README.md` crates.io Install Documentation (Priority: P3)

**Goal**: Document `cargo install gh-starry --locked` clearly in `README.md` without advertising deferred Homebrew/Scoop channels.

**Independent Test**: Review the `## Installation` section of `README.md` to confirm `cargo install gh-starry --locked` is present and accurate.

- [x] T006 [P] [US3] Add `Option 2: Install from crates.io` (`cargo install gh-starry --locked`) and renumber `Build from Source` to `Option 3` in `README.md`

**Checkpoint**: User Story 3 complete — crates.io installation is documented cleanly.

---

## Phase 5: Polish & Quality Gates

**Purpose**: Verify all mandatory constitution quality gates and clean-tree packaging readiness.

- [x] T007 Run all four mandatory quality gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) and verify `cargo package --locked --allow-dirty --offline` passes with zero warnings across `Cargo.toml`, `.github/workflows/ci.yml`, and `README.md`

---

## Dependencies & Execution Order

- **Phase 1 (T001)**: Already baselined.
- **Phase 2 (US1: T002 → T003 → T004)**: Core MVP — must complete before final verification.
- **Phase 3 (US2: T005)** and **Phase 4 (US3: T006)**: Independent files (`.github/workflows/ci.yml`, `README.md`) — can run in parallel with each other or after T003.
- **Phase 5 (T007)**: Runs after all edits are complete.

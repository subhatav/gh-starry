# Tasks: Basic CLI Support (Help, Version, Update)

**Input**: Design documents from `/specs/021-cli-support/`  
**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/cli-contract.md](contracts/cli-contract.md)

**Tests**: Unit tests and CLI integration tests are included per Constitution Principles III & V.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Maps to user story from `spec.md` (`[US1]`, `[US2]`, `[US3]`)
- Exact file paths included in every task

---

## Phase 1: Setup (Module Skeleton)

**Purpose**: Create the `src/cli/` module and export it from the library crate with zero new dependencies.

- [X] T001 Create `src/cli/mod.rs` and `src/cli/update.rs` module stubs and export `pub mod cli;` in `src/lib.rs`

---

## Phase 2: Foundational (CLI Types & Pure Argument Parser)

**Purpose**: Define typed CLI domain models and pure zero-dependency argument parsing required by all user stories.

- [X] T002 Implement `CliCommand` and `CliError` (using `thiserror`) per `data-model.md` (`CliCommand`, `CliError.UnknownArgument`, `CliError.UnexpectedArguments`, `CliError.UpdateCheckFailed`) in `src/cli/mod.rs`
- [X] T003 Implement pure `parse_args<I, S>(args: I) -> Result<CliCommand, CliError>` in `src/cli/mod.rs` supporting zero args (`RunTui`), `help`/`-h`/`--help` (`Help`), `update -h`/`update --help`/`-u -h`/`--update --help` (`UpdateHelp`), `version`/`-v`/`-V`/`--version` (`Version`), `update`/`-u`/`--update` (`Update`), and rejecting unknown/extra arguments per `contracts/cli-contract.md`
- [X] T004 Add comprehensive unit tests for `parse_args` covering all valid forms, aliases, and invalid/conflicting argument combinations in `src/cli/mod.rs`

**Checkpoint**: Pure CLI parsing compiles and passes unit tests with zero new dependencies.

---

## Phase 3: User Story 1 & 2 — Default TUI Launch + Standard Help & Version Output (Priority: P1)  MVP

**Goal**: Running `gh-starry` with no arguments launches the TUI unchanged; `help`/`-h`/`--help`, `update -h`/`--help`, and `version`/`-v`/`-V`/`--version` print to stdout and exit `0` without entering raw mode or requiring auth; invalid arguments print to stderr and exit `2` without entering the TUI.

**Independent Test**: Run `tests/cli.rs` against the compiled `gh-starry` binary in a non-TTY environment without `GITHUB_TOKEN`.

- [X] T005 [US2] Implement `format_help()`, `format_update_help()`, and `format_version()` matching `contracts/cli-contract.md` using `env!("CARGO_PKG_VERSION")` in `src/cli/mod.rs`
- [X] T006 [US1] [US2] Wire early CLI dispatch at the start of `main()` in `src/main.rs` (before `TerminalGuard::enter()` and `resolve_token()`) so `CliCommand::RunTui` falls through to the existing TUI startup unchanged, `Help`/`UpdateHelp`/`Version` print to stdout and exit `0`, and parse errors print to stderr with `--help` hint and exit `2`
- [X] T007 [P] [US2] Add CLI integration tests in `tests/cli.rs` spawning the compiled `gh-starry` binary to verify `--help`, `-h`, `help`, `update --help`, `--version`, `-V`, `-v`, `version`, and invalid args (`--unknown`, `foo`, `update --unknown`) exit with expected codes and stdout/stderr without requiring a TTY or auth

**Checkpoint**: US1 and US2 are complete, independently testable, and package-manager smoke-test ready.

---

## Phase 4: User Story 3 — Package-Manager-Safe `update` Command (Priority: P2)

**Goal**: `gh-starry update` (`-u`, `--update`) queries the latest GitHub Release, compares versions accurately, detects the installation method (Homebrew, Scoop, Cargo, `gh` CLI extension, or standalone), and prints exact upgrade instructions without modifying any binary on disk.

**Independent Test**: Unit tests cover semver parsing/comparison, install-method detection across macOS/Linux/Windows/symlinked paths, and output formatting for both up-to-date and update-available outcomes.

- [X] T008 [P] [US3] Implement `SemVer` (`SemVer.major`, `SemVer.minor`, `SemVer.patch`, `SemVer.is_prerelease` per `data-model.md`) with `parse_semver` and `Ord` comparison in `src/cli/update.rs`
- [X] T009 [P] [US3] Implement `InstallMethod` (`Homebrew`, `Scoop`, `GhExtension`, `Cargo`, `Standalone` per `data-model.md`) and pure `detect_install_method(exe_path: &Path, canonical_path: Option<&Path>) -> InstallMethod` in `src/cli/update.rs`
- [X] T010 [US3] Implement `ReleaseInfo` (`ReleaseInfo.tag_name`, `ReleaseInfo.html_url` per `data-model.md`), `UpdateCheckOutcome` (`UpToDate`, `UpdateAvailable`), pure `evaluate_update(...)`, and `format_update_outcome(...)` matching `contracts/cli-contract.md` in `src/cli/update.rs`
- [X] T011 [US3] Implement async `fetch_latest_release()` (reusing `reqwest` with 10s timeout and `User-Agent: gh-starry/<version>`) and `run_update_check()` in `src/cli/update.rs`, and wire `CliCommand::Update` in `src/main.rs` (exiting `0` on success, `1` with concise stderr message on network/API failure)
- [X] T012 [P] [US3] Add unit tests in `src/cli/update.rs` covering `parse_semver` (leading `v`, pre-releases, dev builds newer than latest, numeric ordering `0.10.0 > 0.4.0`), `detect_install_method` (Homebrew Cellar/symlink, Scoop apps/shims, `gh` extension, Cargo `.cargo/bin`, standalone), and `format_update_outcome`

**Checkpoint**: US3 is complete, panic-free, read-only, and 100% unit-tested.

---

## Phase 5: Polish & Quality Gates

**Purpose**: Verify all Constitution Principle V quality gates, documentation alignment, and zero regressions.

- [X] T013 [P] Review `.specify/memory/constitution.md` Principle II and note/clarify non-workflow utility CLI entry points (`help`, `version`, `update`) if approved by the user
- [X] T014 Run all four mandatory quality gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) and manual smoke checks from `specs/021-cli-support/quickstart.md`

---

## Dependencies & Execution Order

- **Phase 1 (T001)** → blocks Phase 2
- **Phase 2 (T002–T004)** → blocks Phase 3 and Phase 4
- **Phase 3 (T005–T007)** → MVP (US1 + US2)
- **Phase 4 (T008–T012)** → US3 (`T008` and `T009` can run in parallel; `T010` depends on `T008`/`T009`; `T011` depends on `T010`; `T012` can run alongside/after `T010`)
- **Phase 5 (T013–T014)** → Final verification after Phases 3 & 4

## Implementation Strategy

- **MVP First**: Complete Phases 1–3 to deliver zero-regression TUI launch + `--help`/`--version` + invalid-arg handling.
- **Incremental Delivery**: Complete Phase 4 for package-manager-safe `update`, then Phase 5 quality gates.

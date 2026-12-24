# Feature Specification: Basic CLI Support (Help, Version, Update)

**Feature Branch**: `feat/cli-support`  
**Created**: 2026-12-24  
**Status**: Draft  
**Input**: User description: "Basic CLI support with help, version, and update commands. Running `gh-starry` with no arguments launches the TUI as today, while standard CLI flags and basic utility subcommands work cleanly without entering the TUI (e.g., `-h`/`--help`, `-V`/`--version`, `update`). Design `gh-starry update` with package-manager safety in mind (crates.io, Homebrew, Scoop, standalone GitHub Releases) so it does not fight package-managed installs or bloat binary size unnecessarily. Keep dependencies and binary size lean. Keep all app workflows strictly inside the TUI per Constitution Principle II."

## Clarifications

### Session 2026-12-24

- Q: How should `gh-starry update` behave when a newer release is available on GitHub? → A: Option A — Check-and-guide (install-method-aware): query the latest GitHub Release, detect how `gh-starry` was installed (Homebrew, Scoop, Cargo, `gh` extension, or standalone), and print the exact upgrade command or release URL without modifying binaries on disk.
- Q: Which exact CLI flags and subcommands should `gh-starry` support in this release? → A: Full symmetric surface — Help: `help`, `-h`, `--help` (and `update -h`/`--help`); Version: `version`, `-v`, `-V`, `--version`; Update: `update`, `-u`, `--update`.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Default TUI Launch Unchanged (Priority: P1)

A user runs `gh-starry` (or `gh starry`) with no arguments and immediately enters the interactive TUI, with zero regression in startup behavior, terminal handling, or authentication flow.

**Why this priority**: Preserving the zero-argument TUI launch is the core contract of `gh-starry` and must remain seamless for existing users.

**Independent Test**: Invoke `gh-starry` with no arguments in an interactive terminal and confirm the TUI starts as before.

**Acceptance Scenarios**:

1. **Given** no CLI arguments are provided, **When** the user runs `gh-starry`, **Then** the application launches the interactive TUI without printing CLI usage output.
2. **Given** the user invokes `gh-starry` via the GitHub CLI extension (`gh starry`) with no arguments, **When** the binary starts, **Then** it launches the interactive TUI normally.

---

### User Story 2 - Standard Help and Version Output (Priority: P1)

A user, CI script, or package manager smoke test runs `gh-starry --help` (`-h`) or `gh-starry --version` (`-V`) to inspect usage or verify the installed binary version without initializing the terminal UI or requiring a TTY or GitHub authentication.

**Why this priority**: `--help` and `--version` are universal CLI conventions and are directly needed for Homebrew/Scoop packaging smoke tests and user discoverability.

**Independent Test**: Run `gh-starry --help`, `gh-starry -h`, `gh-starry --version`, and `gh-starry -V` in a non-TTY environment without `GITHUB_TOKEN` and verify stdout output and exit code `0`.

**Acceptance Scenarios**:

1. **Given** any terminal or non-TTY environment without authentication, **When** the user runs `gh-starry --help` or `gh-starry -h`, **Then** the command prints clear usage text (description, usage, available flags/subcommands, and a note that running with no arguments launches the TUI) to stdout and exits with status `0`.
2. **Given** any terminal or non-TTY environment without authentication, **When** the user runs `gh-starry --version` or `gh-starry -V`, **Then** the command prints `gh-starry <version>` matching the package version to stdout and exits with status `0`.
3. **Given** an unrecognized flag or subcommand (e.g., `gh-starry --unknown` or `gh-starry foo`), **When** the user runs the command, **Then** the application prints a concise error message with a hint to run `--help` to stderr, does NOT enter the TUI, and exits with a non-zero exit code.

---

### User Story 3 - Package-Manager-Safe `update` Command (Priority: P2)

A user runs `gh-starry update` to check for a newer release of `gh-starry` and either receive clear, install-method-appropriate upgrade instructions or safely update according to how the binary was installed, without corrupting Homebrew, Scoop, Cargo, or `gh` extension managed installations.

**Why this priority**: `gh-starry` is distributed via multiple channels (`crates.io`, Homebrew, Scoop, `gh` extension, and standalone GitHub Releases). Fighting package managers causes broken installs, permission errors, and bloated binaries.

**Independent Test**: Run `gh-starry update` against a mocked or live latest-release response across simulated install contexts (Homebrew, Scoop, Cargo, standalone) and verify safe, deterministic behavior without entering the TUI.

**Acceptance Scenarios**:

1. **Given** the user runs `gh-starry update` when already on the latest version, **When** the version check completes, **Then** the command prints an up-to-date message to stdout and exits with status `0`.
2. **Given** a newer release exists on GitHub Releases, **When** the user runs `gh-starry update`, **Then** the command reports the current and latest versions, detects the installation method (Homebrew, Scoop, Cargo, `gh` CLI extension, or standalone), and prints the exact upgrade command (or GitHub Release URL for standalone installs) without modifying any binary on disk.
3. **Given** the user is offline or GitHub Releases is unreachable, **When** the user runs `gh-starry update`, **Then** the command prints a clear, non-panicking error message to stderr and exits with a non-zero exit code.

---

### Edge Cases

- Running `gh-starry --help` or `gh-starry --version` in a headless/non-TTY environment (such as Homebrew/Scoop `test` blocks or CI pipes) MUST NOT fail with terminal raw-mode errors.
- Running `gh-starry` with no `GITHUB_TOKEN` or `gh` CLI installed MUST still succeed for `--help`, `--version`, and `update` (public GitHub Releases API).
- Conflicting or extra arguments (e.g., `gh-starry update --unknown`, `gh-starry --version --unknown`, or unexpected positional arguments) MUST fail cleanly with a usage error on stderr and a non-zero exit code without launching the TUI.
- Pre-release or dev version comparisons (e.g., local build newer than latest GitHub release tag, or leading `v` prefix on release tags like `v0.5.0`) MUST be compared accurately without falsely prompting to "upgrade" to an older version.
- Symlinked binaries (common in Homebrew `/opt/homebrew/bin/gh-starry -> ../Cellar/...` and Scoop shims) MUST be handled cleanly when detecting installation method.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Running `gh-starry` with no arguments MUST launch the interactive TUI identically to current behavior.
- **FR-002**: The CLI MUST support `help`, `-h`, and `--help` (as well as `update -h` / `update --help`) to display concise, accurate usage information to stdout and exit with status `0` without entering raw mode or requiring authentication.
- **FR-003**: The CLI MUST support `version`, `-v`, `-V`, and `--version` to display the application name and version (`gh-starry <version>`) to stdout and exit with status `0` without entering raw mode or requiring authentication.
- **FR-004**: The CLI MUST support `update`, `-u`, and `--update` to check the latest `gh-starry` release on GitHub without entering the TUI.
- **FR-005**: The supported CLI surface for this release MUST be strictly bounded to:
  - No arguments → launch interactive TUI
  - Help: `help`, `-h`, `--help` (plus `update -h` / `update --help` for update-specific usage)
  - Version: `version`, `-v`, `-V`, `--version`
  - Update: `update`, `-u`, `--update`
- **FR-006**: When a newer release is available on GitHub Releases, `gh-starry update` MUST use a check-and-guide model: detect the installation method from the running binary path (Homebrew, Scoop, Cargo, `gh` CLI extension, or standalone) and print the current version, latest version, and the exact native upgrade command (or release URL for standalone installs) to stdout without downloading or modifying any binary on disk.
- **FR-007**: Unrecognized flags, unknown subcommands, or invalid argument combinations MUST print a clear error message to stderr (with a hint to run `--help`), exit with a non-zero status code, and MUST NOT launch the TUI.
- **FR-008**: All application workflows (sync, organize, sort, reorder, export, account switching, theme selection) MUST remain strictly inside the TUI, preserving Constitution Principle II.
- **FR-009**: CLI argument parsing and `update` implementation MUST keep dependencies and release binary size lean, reusing existing dependencies (such as `reqwest` and `serde_json`) where applicable.

### Key Entities

- **CLI Command**: Parsed invocation intent — launch TUI (default), print help, print version, or run `update` (with any clarified sub-flags).
- **Install Method**: Detected distribution channel of the running binary (e.g., Homebrew, Scoop, Cargo/crates.io, GitHub CLI extension, or standalone binary) used to provide accurate upgrade guidance or guard self-update.
- **Release Info**: Latest release metadata from GitHub Releases (tag/version and release page URL).

## Assumptions & Constitution Note

- **Constitution Principle II Clarification**: `.specify/memory/constitution.md` Principle II currently states "`gh-starry` MUST remain a pure TUI with no CLI subcommands or CLI export flags; all workflows (sync, organize, sort, reorder, export) MUST live inside the TUI." Adding non-workflow utility CLI entry points (`-h`/`--help`, `-V`/`--version`, `update`) preserves the spirit of Principle II (all app workflows remain strictly inside the TUI) and should be noted as a minor clarification if desired.
- **Public Releases Endpoint**: `gh-starry update` queries the public GitHub Releases API for `subhatav/gh-starry` and does not require a GitHub authentication token (though it should respect `HTTP_PROXY`/`HTTPS_PROXY` via existing `reqwest` configuration and send a proper `User-Agent` header).
- **Semantic Version Comparison**: Release tags formatted as `vX.Y.Z` are compared numerically against the compiled `CARGO_PKG_VERSION`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: `gh-starry --help`, `gh-starry -h`, `gh-starry --version`, and `gh-starry -V` execute in under 100ms in a non-TTY environment without authentication and exit with code `0`.
- **SC-002**: `gh-starry` with no arguments launches the TUI with zero behavioral regressions across all existing tests.
- **SC-003**: `gh-starry` with any invalid flag or subcommand exits non-zero with a helpful stderr message and never enters alternate-screen or raw mode.
- **SC-004**: `gh-starry update` accurately detects whether an update is available and never modifies binaries managed by Homebrew, Scoop, Cargo, or `gh` CLI extensions.
- **SC-005**: All four mandatory quality gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) pass with zero warnings.

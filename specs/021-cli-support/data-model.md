# Data Model: Basic CLI Support (Help, Version, Update)

**Feature**: `021-cli-support`  
**Module**: `src/cli/`

## Entities

### 1. `CliCommand`

Represents the parsed user invocation intent before any terminal or network initialization.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CliCommand {
    /// No arguments provided — launch the interactive TUI.
    RunTui,
    /// `help`, `-h`, or `--help` — print top-level usage and exit 0.
    Help,
    /// `update -h` or `update --help` — print update command usage and exit 0.
    UpdateHelp,
    /// `version`, `-v`, `-V`, or `--version` — print `gh-starry <version>` and exit 0.
    Version,
    /// `update`, `-u`, or `--update` — check latest GitHub release and print upgrade guidance.
    Update,
}
```

### 2. `CliError`

Typed domain error (`thiserror::Error`) for CLI argument parsing and update-check failures.

- `UnknownArgument(String)`: Unrecognized flag or subcommand.
- `UnexpectedArguments(String)`: Extra or conflicting arguments (e.g., `gh-starry --version extra` or `gh-starry update --foo`).
- `UpdateCheckFailed(String)`: Network, timeout, HTTP status (including rate limit), or JSON parsing failure when querying GitHub Releases.

### 3. `InstallMethod`

Detected installation channel of the running binary, used to tailor `gh-starry update` guidance.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallMethod {
    Homebrew,
    Scoop,
    GhExtension,
    Cargo,
    Standalone,
}
```

**Mapping to upgrade guidance**:
- `Homebrew` → `brew upgrade gh-starry`
- `Scoop` → `scoop update gh-starry`
- `GhExtension` → `gh extension upgrade starry`
- `Cargo` → `cargo install gh-starry --locked`
- `Standalone` → release page URL (`html_url`)

### 4. `SemVer`

Minimal semantic version representation for comparing `CARGO_PKG_VERSION` against GitHub Release tags.

- Fields: `major: u64`, `minor: u64`, `patch: u64`, `is_prerelease: bool`
- Parsing rules:
  - Strip optional leading `v` or `V`.
  - Split optional `-prerelease` / `+build` suffixes.
  - Require three numeric components `major.minor.patch`.
- Ordering rules:
  - Compare `(major, minor, patch)` numerically.
  - For equal `(major, minor, patch)`, stable (`is_prerelease == false`) > pre-release (`is_prerelease == true`).

### 5. `ReleaseInfo`

Deserialized subset of `GET https://api.github.com/repos/subhatav/gh-starry/releases/latest`.

- `tag_name: String` (e.g., `"v0.5.0"`)
- `html_url: String` (e.g., `"https://github.com/subhatav/gh-starry/releases/tag/v0.5.0"`)

### 6. `UpdateCheckOutcome`

Pure result of comparing current version against `ReleaseInfo`.

- `UpToDate { current: String, latest: String }` (when `current >= latest`)
- `UpdateAvailable { current: String, latest: String, release_url: String, install_method: InstallMethod }` (when `latest > current`)

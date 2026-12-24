pub mod update;

use thiserror::Error;

/// Parsed top-level CLI invocation intent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CliCommand {
    /// No arguments provided — launch the interactive TUI.
    RunTui,
    /// `help`, `-h`, or `--help` — print top-level usage and exit 0.
    Help,
    /// `update -h` / `update --help` / `-u -h` / `--update --help` — print update usage and exit 0.
    UpdateHelp,
    /// `version`, `-v`, `-V`, or `--version` — print `gh-starry <version>` and exit 0.
    Version,
    /// `update`, `-u`, or `--update` — check latest GitHub release and print upgrade guidance.
    Update,
}

/// Errors produced by CLI argument parsing or update checks.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum CliError {
    #[error("unknown argument: '{0}'")]
    UnknownArgument(String),

    #[error("unexpected argument: '{0}'")]
    UnexpectedArguments(String),

    #[error("update check failed: {0}")]
    UpdateCheckFailed(String),
}

/// Parses CLI arguments (excluding `argv[0]`) into a [`CliCommand`].
///
/// # Errors
///
/// Returns [`CliError::UnknownArgument`] for unrecognized flags/subcommands or
/// [`CliError::UnexpectedArguments`] for extra/conflicting arguments.
pub fn parse_args<I, S>(args: I) -> Result<CliCommand, CliError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let tokens: Vec<String> = args
        .into_iter()
        .map(|arg| arg.as_ref().to_owned())
        .collect();

    match tokens.as_slice() {
        [] => Ok(CliCommand::RunTui),
        [first] => match first.as_str() {
            "help" | "-h" | "--help" => Ok(CliCommand::Help),
            "version" | "-v" | "-V" | "--version" => Ok(CliCommand::Version),
            "update" | "-u" | "--update" => Ok(CliCommand::Update),
            other => Err(CliError::UnknownArgument(other.to_owned())),
        },
        [first, second] => match (first.as_str(), second.as_str()) {
            ("update" | "-u" | "--update", "-h" | "--help") => Ok(CliCommand::UpdateHelp),
            (
                "help" | "-h" | "--help" | "version" | "-v" | "-V" | "--version" | "update" | "-u"
                | "--update",
                extra,
            ) => Err(CliError::UnexpectedArguments(extra.to_owned())),
            (other, _) => Err(CliError::UnknownArgument(other.to_owned())),
        },
        [first, second, ..] => match first.as_str() {
            "help" | "-h" | "--help" | "version" | "-v" | "-V" | "--version" | "update" | "-u"
            | "--update" => Err(CliError::UnexpectedArguments(second.clone())),
            other => Err(CliError::UnknownArgument(other.to_owned())),
        },
    }
}

/// Formats the standard version string (`gh-starry <version>`).
#[must_use]
pub fn format_version() -> String {
    format!("gh-starry {}", env!("CARGO_PKG_VERSION"))
}

/// Formats the top-level CLI help message.
#[must_use]
pub fn format_help() -> String {
    format!(
        "\
gh-starry {version}
{description}

USAGE:
    gh-starry [COMMAND | OPTIONS]

Run with no arguments to launch the interactive TUI.

COMMANDS:
    help       Print this help message
    version    Print version information
    update     Check for a newer release and show upgrade instructions

OPTIONS:
    -h, --help         Print this help message
    -v, -V, --version  Print version information
    -u, --update       Check for a newer release and show upgrade instructions",
        version = env!("CARGO_PKG_VERSION"),
        description = env!("CARGO_PKG_DESCRIPTION"),
    )
}

/// Formats the `update` subcommand help message.
#[must_use]
pub fn format_update_help() -> String {
    "\
USAGE:
    gh-starry update
    gh-starry -u | --update

Checks the latest GitHub Release for gh-starry, detects how this binary was
installed (Homebrew, Scoop, gh extension, Cargo, or standalone), and prints
the appropriate upgrade command or release URL without modifying binaries."
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_args_launches_tui() {
        let empty: [&str; 0] = [];
        assert_eq!(parse_args(empty), Ok(CliCommand::RunTui));
    }

    #[test]
    fn help_variants_parse() {
        for arg in ["help", "-h", "--help"] {
            assert_eq!(parse_args([arg]), Ok(CliCommand::Help));
        }
    }

    #[test]
    fn update_help_variants_parse() {
        for args in [
            ["update", "-h"],
            ["update", "--help"],
            ["-u", "-h"],
            ["--update", "--help"],
        ] {
            assert_eq!(parse_args(args), Ok(CliCommand::UpdateHelp));
        }
    }

    #[test]
    fn version_variants_parse() {
        for arg in ["version", "-v", "-V", "--version"] {
            assert_eq!(parse_args([arg]), Ok(CliCommand::Version));
        }
    }

    #[test]
    fn update_variants_parse() {
        for arg in ["update", "-u", "--update"] {
            assert_eq!(parse_args([arg]), Ok(CliCommand::Update));
        }
    }

    #[test]
    fn unknown_and_extra_args_fail() {
        assert_eq!(
            parse_args(["--unknown"]),
            Err(CliError::UnknownArgument("--unknown".to_owned()))
        );
        assert_eq!(
            parse_args(["foo"]),
            Err(CliError::UnknownArgument("foo".to_owned()))
        );
        assert_eq!(
            parse_args(["--version", "extra"]),
            Err(CliError::UnexpectedArguments("extra".to_owned()))
        );
        assert_eq!(
            parse_args(["update", "--unknown"]),
            Err(CliError::UnexpectedArguments("--unknown".to_owned()))
        );
        assert_eq!(
            parse_args(["help", "update"]),
            Err(CliError::UnexpectedArguments("update".to_owned()))
        );
    }

    #[test]
    fn version_and_help_format_contain_package_version() {
        let version = env!("CARGO_PKG_VERSION");
        assert_eq!(format_version(), format!("gh-starry {version}"));
        assert!(format_help().contains(version));
        assert!(format_help().contains("interactive TUI"));
        assert!(format_update_help().contains("gh-starry update"));
    }
}

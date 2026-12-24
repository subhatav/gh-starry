use std::cmp::Ordering;
use std::path::Path;
use std::time::Duration;

use serde::Deserialize;

use crate::cli::CliError;

const LATEST_RELEASE_URL: &str = "https://api.github.com/repos/subhatav/gh-starry/releases/latest";
const HTTP_TIMEOUT: Duration = Duration::from_secs(10);

/// Detected distribution channel of the running binary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallMethod {
    Homebrew,
    Scoop,
    GhExtension,
    Cargo,
    Standalone,
}

impl InstallMethod {
    /// Human-readable label for the detected package manager.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Homebrew => "Homebrew",
            Self::Scoop => "Scoop",
            Self::GhExtension => "GitHub CLI extension",
            Self::Cargo => "Cargo",
            Self::Standalone => "Standalone binary",
        }
    }

    /// Native upgrade command for package-managed installs, or `None` for standalone binaries.
    #[must_use]
    pub const fn upgrade_command(self) -> Option<&'static str> {
        match self {
            Self::Homebrew => Some("brew upgrade gh-starry"),
            Self::Scoop => Some("scoop update gh-starry"),
            Self::GhExtension => Some("gh extension upgrade starry"),
            Self::Cargo => Some("cargo install gh-starry --locked"),
            Self::Standalone => None,
        }
    }
}

/// Minimal semantic version for comparing `CARGO_PKG_VERSION` against release tags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub is_prerelease: bool,
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch, !self.is_prerelease).cmp(&(
            other.major,
            other.minor,
            other.patch,
            !other.is_prerelease,
        ))
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Parses a semantic version string such as `"0.4.0"`, `"v0.5.0"`, or `"v0.5.0-rc.1"`.
#[must_use]
pub fn parse_semver(raw: &str) -> Option<SemVer> {
    let trimmed = raw
        .trim()
        .strip_prefix('v')
        .or_else(|| raw.trim().strip_prefix('V'))
        .unwrap_or_else(|| raw.trim());
    let without_build = trimmed.split('+').next()?;
    let (core, is_prerelease) = match without_build.split_once('-') {
        Some((base, _)) => (base, true),
        None => (without_build, false),
    };

    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }

    Some(SemVer {
        major,
        minor,
        patch,
        is_prerelease,
    })
}

/// Detects the installation method from the raw executable path and optional canonicalized target.
#[must_use]
pub fn detect_install_method(exe_path: &Path, canonical_path: Option<&Path>) -> InstallMethod {
    for path in [canonical_path, Some(exe_path)].into_iter().flatten() {
        let normalized = path.to_string_lossy().replace('\\', "/").to_lowercase();

        if normalized.contains("/cellar/gh-starry/")
            || normalized.contains("/homebrew/")
            || normalized.contains("/linuxbrew/")
        {
            return InstallMethod::Homebrew;
        }
        if normalized.contains("/scoop/apps/gh-starry/") || normalized.contains("/scoop/shims/") {
            return InstallMethod::Scoop;
        }
        if normalized.contains("/gh/extensions/gh-starry") {
            return InstallMethod::GhExtension;
        }
        if normalized.contains("/.cargo/bin/") {
            return InstallMethod::Cargo;
        }
    }

    InstallMethod::Standalone
}

/// Subset of GitHub's latest-release API response.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub html_url: String,
}

/// Pure result of comparing the running version against the latest GitHub release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateCheckOutcome {
    UpToDate {
        current: String,
        latest: String,
    },
    UpdateAvailable {
        current: String,
        latest: String,
        release_url: String,
        install_method: InstallMethod,
    },
}

/// Compares `current_version` against `release` and produces an [`UpdateCheckOutcome`].
///
/// # Errors
///
/// Returns [`CliError::UpdateCheckFailed`] if either version cannot be parsed as semver.
pub fn evaluate_update(
    current_version: &str,
    release: &ReleaseInfo,
    install_method: InstallMethod,
) -> Result<UpdateCheckOutcome, CliError> {
    let current = parse_semver(current_version).ok_or_else(|| {
        CliError::UpdateCheckFailed(format!("invalid current version: '{current_version}'"))
    })?;
    let latest = parse_semver(&release.tag_name).ok_or_else(|| {
        CliError::UpdateCheckFailed(format!("invalid release tag: '{}'", release.tag_name))
    })?;

    if latest > current {
        let latest_clean = release
            .tag_name
            .trim()
            .strip_prefix('v')
            .or_else(|| release.tag_name.trim().strip_prefix('V'))
            .unwrap_or_else(|| release.tag_name.trim());
        Ok(UpdateCheckOutcome::UpdateAvailable {
            current: current_version.to_owned(),
            latest: latest_clean.to_owned(),
            release_url: release.html_url.clone(),
            install_method,
        })
    } else {
        Ok(UpdateCheckOutcome::UpToDate {
            current: current_version.to_owned(),
            latest: release.tag_name.clone(),
        })
    }
}

/// Formats an [`UpdateCheckOutcome`] for stdout per `contracts/cli-contract.md`.
#[must_use]
pub fn format_update_outcome(outcome: &UpdateCheckOutcome) -> String {
    match outcome {
        UpdateCheckOutcome::UpToDate { current, latest } => {
            format!("gh-starry {current} is up to date (latest: {latest}).")
        }
        UpdateCheckOutcome::UpdateAvailable {
            current,
            latest,
            release_url,
            install_method,
        } => match install_method.upgrade_command() {
            Some(cmd) => format!(
                "\
A new version of gh-starry is available: {current} -> {latest}
Detected installation: {label}
Upgrade with:
  {cmd}
Release notes: {release_url}",
                label = install_method.label(),
            ),
            None => format!(
                "\
A new version of gh-starry is available: {current} -> {latest}
Download the latest release:
  {release_url}"
            ),
        },
    }
}

/// Queries the public GitHub Releases API for the latest `gh-starry` release.
///
/// # Errors
///
/// Returns [`CliError::UpdateCheckFailed`] on HTTP, timeout, rate-limit, or JSON errors.
pub async fn fetch_latest_release() -> Result<ReleaseInfo, CliError> {
    let client = reqwest::Client::builder()
        .timeout(HTTP_TIMEOUT)
        .user_agent(format!("gh-starry/{}", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|err| CliError::UpdateCheckFailed(err.to_string()))?;

    let response = client
        .get(LATEST_RELEASE_URL)
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .send()
        .await
        .map_err(|err| CliError::UpdateCheckFailed(err.to_string()))?;

    let status = response.status();
    if status == reqwest::StatusCode::FORBIDDEN || status == reqwest::StatusCode::TOO_MANY_REQUESTS
    {
        return Err(CliError::UpdateCheckFailed(
            "GitHub API rate limit reached; try again later".to_owned(),
        ));
    }
    if !status.is_success() {
        return Err(CliError::UpdateCheckFailed(format!(
            "GitHub Releases API returned HTTP {status}"
        )));
    }

    response
        .json::<ReleaseInfo>()
        .await
        .map_err(|err| CliError::UpdateCheckFailed(err.to_string()))
}

/// Runs the end-to-end read-only update check and returns the formatted stdout message.
///
/// # Errors
///
/// Returns [`CliError::UpdateCheckFailed`] if the release check or version parsing fails.
pub async fn run_update_check() -> Result<String, CliError> {
    let release = fetch_latest_release().await?;
    let install_method = std::env::current_exe().map_or(InstallMethod::Standalone, |exe_path| {
        let canonical = std::fs::canonicalize(&exe_path).ok();
        detect_install_method(&exe_path, canonical.as_deref())
    });
    let outcome = evaluate_update(env!("CARGO_PKG_VERSION"), &release, install_method)?;
    Ok(format_update_outcome(&outcome))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_compares_semver() {
        let v040 = parse_semver("0.4.0");
        let v0100 = parse_semver("v0.10.0");
        let v050_rc = parse_semver("v0.5.0-rc.1");
        let v050 = parse_semver("0.5.0");

        assert!(v040.is_some());
        assert!(v0100 > v040);
        assert!(v050 > v050_rc);
        assert!(parse_semver("not-a-version").is_none());
        assert!(parse_semver("1.2").is_none());
    }

    #[test]
    fn detects_all_install_methods() {
        assert_eq!(
            detect_install_method(
                Path::new("/opt/homebrew/bin/gh-starry"),
                Some(Path::new(
                    "/opt/homebrew/Cellar/gh-starry/0.4.0/bin/gh-starry"
                )),
            ),
            InstallMethod::Homebrew
        );
        assert_eq!(
            detect_install_method(
                Path::new(r"C:\Users\dev\scoop\shims\gh-starry.exe"),
                Some(Path::new(
                    r"C:\Users\dev\scoop\apps\gh-starry\current\gh-starry.exe"
                )),
            ),
            InstallMethod::Scoop
        );
        assert_eq!(
            detect_install_method(
                Path::new("/Users/dev/.local/share/gh/extensions/gh-starry/gh-starry"),
                None,
            ),
            InstallMethod::GhExtension
        );
        assert_eq!(
            detect_install_method(Path::new("/Users/dev/.cargo/bin/gh-starry"), None),
            InstallMethod::Cargo
        );
        assert_eq!(
            detect_install_method(Path::new("/usr/local/bin/gh-starry"), None),
            InstallMethod::Standalone
        );
    }

    #[test]
    fn evaluates_and_formats_up_to_date_and_dev_builds() {
        let release = ReleaseInfo {
            tag_name: "v0.4.0".to_owned(),
            html_url: "https://github.com/subhatav/gh-starry/releases/tag/v0.4.0".to_owned(),
        };

        let equal = evaluate_update("0.4.0", &release, InstallMethod::Homebrew);
        assert_eq!(
            equal.as_ref().map(format_update_outcome),
            Ok("gh-starry 0.4.0 is up to date (latest: v0.4.0).".to_owned())
        );

        let dev_newer = evaluate_update("0.5.0", &release, InstallMethod::Standalone);
        assert!(matches!(dev_newer, Ok(UpdateCheckOutcome::UpToDate { .. })));
    }

    #[test]
    fn formats_update_available_for_package_manager_and_standalone() {
        let release = ReleaseInfo {
            tag_name: "v0.5.0".to_owned(),
            html_url: "https://github.com/subhatav/gh-starry/releases/tag/v0.5.0".to_owned(),
        };

        let brew = evaluate_update("0.4.0", &release, InstallMethod::Homebrew);
        let brew_text = brew.as_ref().map(format_update_outcome).unwrap_or_default();
        assert!(brew_text.contains("0.4.0 -> 0.5.0"));
        assert!(brew_text.contains("brew upgrade gh-starry"));

        let standalone = evaluate_update("0.4.0", &release, InstallMethod::Standalone);
        let standalone_text = standalone
            .as_ref()
            .map(format_update_outcome)
            .unwrap_or_default();
        assert!(standalone_text.contains("Download the latest release:"));
        assert!(standalone_text.contains(&release.html_url));
    }

    #[test]
    fn evaluates_prerelease_and_rejects_invalid_versions() {
        let stable = ReleaseInfo {
            tag_name: "v0.5.0".to_owned(),
            html_url: "https://github.com/subhatav/gh-starry/releases/tag/v0.5.0".to_owned(),
        };
        let prerelease = ReleaseInfo {
            tag_name: "v0.5.0-rc.1".to_owned(),
            html_url: "https://github.com/subhatav/gh-starry/releases/tag/v0.5.0-rc.1".to_owned(),
        };
        let invalid = ReleaseInfo {
            tag_name: "not-a-version".to_owned(),
            html_url: "https://github.com/subhatav/gh-starry/releases".to_owned(),
        };

        assert!(matches!(
            evaluate_update("0.5.0-rc.1", &stable, InstallMethod::Cargo),
            Ok(UpdateCheckOutcome::UpdateAvailable { .. })
        ));
        assert!(matches!(
            evaluate_update("0.5.0", &prerelease, InstallMethod::Cargo),
            Ok(UpdateCheckOutcome::UpToDate { .. })
        ));
        assert!(matches!(
            evaluate_update("0.5.0", &invalid, InstallMethod::Cargo),
            Err(CliError::UpdateCheckFailed(_))
        ));
        assert!(matches!(
            evaluate_update("bad", &stable, InstallMethod::Cargo),
            Err(CliError::UpdateCheckFailed(_))
        ));
    }
}

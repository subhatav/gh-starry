use std::process::Command;

use thiserror::Error;

/// Errors returned during GitHub authentication token resolution.
#[derive(Debug, Error)]
pub enum AuthError {
    #[error(
        "no GitHub token found: set GITHUB_TOKEN or GH_TOKEN, or authenticate with `gh auth login`"
    )]
    MissingToken,
    #[error("failed to execute `gh auth token`: {0}")]
    GhCliInvocation(String),
}

/// Resolves a GitHub token in strict precedence order:
/// 1. `GITHUB_TOKEN` environment variable
/// 2. `GH_TOKEN` environment variable
/// 3. `gh auth token` CLI fallback
///
/// Tokens are never written to disk or included in error messages.
///
/// # Errors
///
/// Returns [`AuthError::MissingToken`] if no non-empty token can be resolved from the environment
/// or `gh auth token`.
pub fn resolve_token() -> Result<String, AuthError> {
    resolve_token_with(
        |key| std::env::var(key).ok(),
        || {
            let output = Command::new("gh")
                .args(["auth", "token"])
                .output()
                .map_err(|err| AuthError::GhCliInvocation(err.to_string()))?;
            if !output.status.success() {
                return Err(AuthError::MissingToken);
            }
            let token = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            if token.is_empty() {
                Err(AuthError::MissingToken)
            } else {
                Ok(token)
            }
        },
    )
}

fn resolve_token_with<E, F>(get_env: E, gh_fallback: F) -> Result<String, AuthError>
where
    E: Fn(&str) -> Option<String>,
    F: FnOnce() -> Result<String, AuthError>,
{
    for key in ["GITHUB_TOKEN", "GH_TOKEN"] {
        if let Some(val) = get_env(key) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                return Ok(trimmed.to_owned());
            }
        }
    }
    gh_fallback()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn github_token_takes_precedence_over_gh_token_and_cli() {
        let token = resolve_token_with(
            |key| match key {
                "GITHUB_TOKEN" => Some("  token_from_github_env  ".to_owned()),
                "GH_TOKEN" => Some("token_from_gh_env".to_owned()),
                _ => None,
            },
            || Ok("token_from_cli".to_owned()),
        );
        assert_eq!(token.ok().as_deref(), Some("token_from_github_env"));
    }

    #[test]
    fn gh_token_used_when_github_token_absent_or_blank() {
        let token = resolve_token_with(
            |key| match key {
                "GITHUB_TOKEN" => Some("   ".to_owned()),
                "GH_TOKEN" => Some("token_from_gh_env".to_owned()),
                _ => None,
            },
            || Ok("token_from_cli".to_owned()),
        );
        assert_eq!(token.ok().as_deref(), Some("token_from_gh_env"));
    }

    #[test]
    fn gh_cli_fallback_used_when_env_vars_absent() {
        let token = resolve_token_with(|_| None, || Ok("token_from_cli".to_owned()));
        assert_eq!(token.ok().as_deref(), Some("token_from_cli"));
    }

    #[test]
    fn missing_all_sources_returns_missing_token_error() {
        let result = resolve_token_with(|_| None, || Err(AuthError::MissingToken));
        assert!(matches!(result, Err(AuthError::MissingToken)));
    }
}

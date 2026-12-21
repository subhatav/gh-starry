use std::fmt::Write;

use serde::Serialize;

use crate::domain::Repository;

/// Supported in-TUI export formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Markdown,
    Json,
}

impl ExportFormat {
    #[must_use]
    pub const fn toggled(self) -> Self {
        match self {
            Self::Markdown => Self::Json,
            Self::Json => Self::Markdown,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Markdown => "Markdown (awesome-list)",
            Self::Json => "JSON",
        }
    }

    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Markdown => "md",
            Self::Json => "json",
        }
    }
}

/// Supported in-TUI export scopes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportScope {
    CurrentView,
    AllLists,
}

impl ExportScope {
    #[must_use]
    pub const fn toggled(self) -> Self {
        match self {
            Self::CurrentView => Self::AllLists,
            Self::AllLists => Self::CurrentView,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::CurrentView => "Current View",
            Self::AllLists => "All Star Lists",
        }
    }
}

/// Serializable repository entry for JSON and Markdown export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExportRepo {
    pub name_with_owner: String,
    pub url: String,
    pub description: Option<String>,
    pub stargazer_count: u64,
    pub primary_language: Option<String>,
    pub topics: Vec<String>,
}

impl From<&Repository> for ExportRepo {
    fn from(repo: &Repository) -> Self {
        Self {
            name_with_owner: repo.name_with_owner.clone(),
            url: repo.url.clone(),
            description: repo.description.clone(),
            stargazer_count: repo.stargazer_count,
            primary_language: repo.primary_language.clone(),
            topics: repo.topics.clone(),
        }
    }
}

/// One exported section (either the active view or a single Star List).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExportSection {
    pub title: String,
    pub description: Option<String>,
    pub repos: Vec<ExportRepo>,
}

/// Computes a clean default filename for the chosen scope, view title, and format.
#[must_use]
pub fn default_export_path(scope: ExportScope, view_title: &str, format: ExportFormat) -> String {
    let ext = format.extension();
    match scope {
        ExportScope::AllLists => format!("gh-starry-lists.{ext}"),
        ExportScope::CurrentView => {
            let slug: String = view_title
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() {
                        c.to_ascii_lowercase()
                    } else {
                        '-'
                    }
                })
                .collect();
            let trimmed = slug.trim_matches('-');
            let base = if trimmed.is_empty() { "stars" } else { trimmed };
            format!("{base}.{ext}")
        }
    }
}

/// Renders `sections` as awesome-list style Markdown.
#[must_use]
pub fn export_markdown(sections: &[ExportSection]) -> String {
    let mut out = String::new();
    for (idx, section) in sections.iter().enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        let _ = writeln!(out, "# {}\n", section.title);
        if let Some(desc) = section.description.as_deref().filter(|d| !d.is_empty()) {
            let _ = writeln!(out, "{desc}\n");
        }
        if section.repos.is_empty() {
            out.push_str("_No repositories._\n");
            continue;
        }
        for repo in &section.repos {
            let desc = repo
                .description
                .as_deref()
                .filter(|d| !d.is_empty())
                .map_or_else(String::new, |d| format!(" — {d}"));
            let lang = repo
                .primary_language
                .as_deref()
                .map_or_else(String::new, |l| format!(", {l}"));
            let _ = writeln!(
                out,
                "- [{}]({}){} ({} stars{})",
                repo.name_with_owner, repo.url, desc, repo.stargazer_count, lang
            );
        }
    }
    out
}

/// Renders `sections` as pretty-printed JSON.
///
/// # Errors
///
/// Returns `serde_json::Error` if serialization fails.
pub fn export_json(sections: &[ExportSection]) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(sections)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_sections() -> Vec<ExportSection> {
        vec![ExportSection {
            title: "Rust TUI".to_owned(),
            description: Some("Terminal UI crates".to_owned()),
            repos: vec![ExportRepo {
                name_with_owner: "ratatui/ratatui".to_owned(),
                url: "https://github.com/ratatui/ratatui".to_owned(),
                description: Some("Cook up TUIs".to_owned()),
                stargazer_count: 12_400,
                primary_language: Some("Rust".to_owned()),
                topics: vec!["tui".to_owned()],
            }],
        }]
    }

    #[test]
    fn markdown_export_produces_awesome_list_format() {
        let md = export_markdown(&sample_sections());
        assert!(md.contains("# Rust TUI"));
        assert!(md.contains("Terminal UI crates"));
        assert!(md.contains(
            "- [ratatui/ratatui](https://github.com/ratatui/ratatui) — Cook up TUIs (12400 stars, Rust)"
        ));
    }

    #[test]
    fn json_export_produces_valid_pretty_json() {
        let json = export_json(&sample_sections());
        assert!(json.is_ok());
        if let Ok(text) = json {
            assert!(text.contains("\"name_with_owner\": \"ratatui/ratatui\""));
            assert!(text.contains("\"tui\""));
        }
    }

    #[test]
    fn default_export_path_slugifies_current_view() {
        assert_eq!(
            default_export_path(ExportScope::CurrentView, "Rust TUI", ExportFormat::Markdown),
            "rust-tui.md"
        );
        assert_eq!(
            default_export_path(ExportScope::AllLists, "Rust TUI", ExportFormat::Json),
            "gh-starry-lists.json"
        );
    }
}

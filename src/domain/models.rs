/// A user-defined GitHub Star List.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StarList {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub is_private: bool,
    /// Ordered repository node IDs as returned by GitHub GraphQL.
    pub repo_ids: Vec<String>,
}

/// A starred GitHub repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repository {
    pub id: String,
    pub name_with_owner: String,
    pub description: Option<String>,
    pub stargazer_count: u64,
    pub primary_language: Option<String>,
    pub updated_at: String,
    pub starred_at: String,
    pub url: String,
    /// Repository topic names (e.g., `["rust", "tui"]`).
    pub topics: Vec<String>,
    /// IDs of all `StarList`s containing this repository (empty if uncategorized).
    pub list_ids: Vec<String>,
}

/// Current GitHub GraphQL API quota state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RateLimit {
    pub remaining: u32,
    pub limit: u32,
    pub reset_at: String,
}

/// A complete, consistent snapshot fetched from GitHub.com.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncSnapshot {
    pub viewer_login: Option<String>,
    pub lists: Vec<StarList>,
    pub repos: Vec<Repository>,
    pub rate_limit: RateLimit,
}

/// Current stage of an active GitHub sync or manual refresh.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SyncPhase {
    #[default]
    Connecting,
    FetchingLists,
    FetchingRepos,
}

/// Incremental progress snapshot emitted during initial sync and manual refresh.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SyncProgress {
    pub phase: SyncPhase,
    pub lists_loaded: usize,
    pub lists_total: Option<usize>,
    pub repos_loaded: usize,
    pub repos_total: Option<usize>,
}

impl SyncProgress {
    /// Formats a concise, human-readable progress summary for the header and loading state.
    #[must_use]
    pub fn format_summary(&self) -> String {
        match self.phase {
            SyncPhase::Connecting => "Connecting to GitHub...".to_owned(),
            SyncPhase::FetchingLists => {
                let lists_part = match self.lists_total {
                    Some(total) => format!("Syncing Star Lists... {}/{total}", self.lists_loaded),
                    None => format!("Syncing Star Lists... {} loaded", self.lists_loaded),
                };
                if self.repos_loaded > 0 {
                    format!("{lists_part} | Starred repos: {} loaded", self.repos_loaded)
                } else {
                    lists_part
                }
            }
            SyncPhase::FetchingRepos => {
                let lists_part = match self.lists_total {
                    Some(total) => format!("Star Lists: {}/{total}", self.lists_loaded),
                    None => format!("Star Lists: {}", self.lists_loaded),
                };
                let repos_part = match self.repos_total {
                    Some(total) => format!("Starred repos: {}/{total}", self.repos_loaded),
                    None => format!("Starred repos: {} loaded", self.repos_loaded),
                };
                format!("{lists_part} | {repos_part}")
            }
        }
    }
}

/// A user-defined GitHub Star List.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StarList {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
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

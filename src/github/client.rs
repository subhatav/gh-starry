use std::collections::HashMap;

use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderValue, USER_AGENT};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::json;
use thiserror::Error;

use crate::domain::{RateLimit, Repository, StarList, SyncPhase, SyncProgress, SyncSnapshot};
use crate::github::queries::{
    CREATE_USER_LIST_MUTATION, CreateUserListData, DELETE_USER_LIST_MUTATION, DeleteUserListData,
    FETCH_LIST_ITEMS_QUERY, FETCH_STARRED_REPOS_QUERY, FETCH_USER_LISTS_QUERY,
    FETCH_VIEWER_LOGIN_QUERY, GraphQlRequest, GraphQlResponse, ListItemsPageData, RateLimitDto,
    StarredReposData, UPDATE_USER_LIST_MUTATION, UPDATE_USER_LISTS_FOR_ITEM_MUTATION,
    UpdateUserListData, UpdateUserListsData, UserListsData, ViewerLoginData,
};

const GITHUB_GRAPHQL_ENDPOINT: &str = "https://api.github.com/graphql";

/// Errors returned by the GitHub GraphQL client.
#[derive(Debug, Error)]
pub enum GitHubError {
    #[error("invalid authentication header value")]
    InvalidTokenHeader,
    #[error("HTTP client initialization failed: {0}")]
    ClientInit(String),
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("GitHub API returned HTTP {status}: {body}")]
    HttpStatus { status: u16, body: String },
    #[error("GitHub GraphQL error: {0}")]
    GraphQl(String),
    #[error("GitHub GraphQL response missing `data` payload")]
    MissingData,
}

/// Asynchronous GitHub GraphQL API v4 client.
#[derive(Debug, Clone)]
pub struct GitHubClient {
    http: reqwest::Client,
    endpoint: String,
}

impl GitHubClient {
    /// Creates a new `GitHubClient` using pure-Rust TLS (`rustls-tls`) and automatic proxy support.
    ///
    /// # Errors
    ///
    /// Returns [`GitHubError::InvalidTokenHeader`] if the token contains invalid HTTP header bytes,
    /// or [`GitHubError::ClientInit`] if the underlying HTTP client fails to build.
    pub fn new(token: &str) -> Result<Self, GitHubError> {
        let mut headers = HeaderMap::new();
        let auth_val = HeaderValue::from_str(&format!("Bearer {token}"))
            .map_err(|_| GitHubError::InvalidTokenHeader)?;
        headers.insert(AUTHORIZATION, auth_val);
        headers.insert(
            USER_AGENT,
            HeaderValue::from_static(concat!("gh-starry/", env!("CARGO_PKG_VERSION"))),
        );
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

        let http = reqwest::Client::builder()
            .default_headers(headers)
            .build()
            .map_err(|err| GitHubError::ClientInit(err.to_string()))?;

        Ok(Self {
            http,
            endpoint: GITHUB_GRAPHQL_ENDPOINT.to_owned(),
        })
    }

    /// Executes a typed GraphQL request and returns the parsed `data` payload.
    async fn execute<V: Serialize, T: DeserializeOwned>(
        &self,
        query: &str,
        variables: V,
    ) -> Result<T, GitHubError> {
        let payload = GraphQlRequest { query, variables };
        let response = self.http.post(&self.endpoint).json(&payload).send().await?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(GitHubError::HttpStatus {
                status: status.as_u16(),
                body,
            });
        }
        let parsed: GraphQlResponse<T> = response.json().await?;
        if let Some(errors) = parsed.errors
            && !errors.is_empty()
        {
            let joined = errors
                .into_iter()
                .map(|e| e.message)
                .collect::<Vec<_>>()
                .join("; ");
            return Err(GitHubError::GraphQl(joined));
        }
        parsed.data.ok_or(GitHubError::MissingData)
    }

    /// Validates the token and returns the authenticated GitHub login (`viewer { login }`).
    ///
    /// # Errors
    ///
    /// Returns [`GitHubError`] on invalid token (HTTP 401), network, or GraphQL failures.
    pub async fn fetch_viewer_login(&self) -> Result<String, GitHubError> {
        let data: ViewerLoginData = self.execute(FETCH_VIEWER_LOGIN_QUERY, json!({})).await?;
        Ok(data.viewer.login)
    }

    /// Fetches all user Star Lists, all paginated starred repositories, memberships, and rate limit.
    ///
    /// # Errors
    ///
    /// Returns [`GitHubError`] on network, HTTP, or GraphQL failures.
    pub async fn fetch_all(&self) -> Result<SyncSnapshot, GitHubError> {
        self.fetch_all_with_progress(|_| {}).await
    }

    /// Fetches all Star Lists and starred repositories while reporting incremental
    /// [`SyncProgress`] updates after each GraphQL page completes.
    ///
    /// # Errors
    ///
    /// Returns [`GitHubError`] on network, HTTP, or GraphQL failures.
    pub async fn fetch_all_with_progress<F>(
        &self,
        mut on_progress: F,
    ) -> Result<SyncSnapshot, GitHubError>
    where
        F: FnMut(SyncProgress) + Send,
    {
        on_progress(SyncProgress {
            phase: SyncPhase::FetchingLists,
            lists_loaded: 0,
            lists_total: None,
            repos_loaded: 0,
            repos_total: None,
        });

        let (lists, lists_rate_limit, viewer_login) =
            self.fetch_all_lists(&mut on_progress).await?;
        let lists_count = lists.len();

        on_progress(SyncProgress {
            phase: SyncPhase::FetchingRepos,
            lists_loaded: lists_count,
            lists_total: Some(lists_count),
            repos_loaded: 0,
            repos_total: None,
        });

        let (mut repos, repos_rate_limit) = self
            .fetch_all_starred_repos(lists_count, &mut on_progress)
            .await?;
        attach_list_memberships(&lists, &mut repos);
        let rate_limit = repos_rate_limit.or(lists_rate_limit).unwrap_or(RateLimit {
            remaining: 0,
            limit: 5000,
            reset_at: String::new(),
        });
        Ok(SyncSnapshot {
            viewer_login,
            lists,
            repos,
            rate_limit,
        })
    }

    async fn fetch_all_lists<F>(
        &self,
        on_progress: &mut F,
    ) -> Result<(Vec<StarList>, Option<RateLimit>, Option<String>), GitHubError>
    where
        F: FnMut(SyncProgress) + Send,
    {
        let mut lists = Vec::new();
        let mut cursor: Option<String> = None;
        let mut latest_rate_limit: Option<RateLimit>;
        let mut viewer_login: Option<String> = None;

        loop {
            let data: UserListsData = self
                .execute(FETCH_USER_LISTS_QUERY, json!({ "listsCursor": cursor }))
                .await?;
            latest_rate_limit = Some(map_rate_limit(data.rate_limit));
            if viewer_login.is_none() {
                viewer_login = data.viewer.login;
            }

            for node in data.viewer.lists.nodes.into_iter().flatten() {
                let mut repo_ids: Vec<String> = node
                    .items
                    .nodes
                    .into_iter()
                    .flatten()
                    .filter_map(|item| item.id)
                    .collect();

                if node.items.page_info.has_next_page {
                    let (extra_ids, rl) = self
                        .fetch_remaining_list_items(&node.id, node.items.page_info.end_cursor)
                        .await?;
                    repo_ids.extend(extra_ids);
                    if let Some(rl) = rl {
                        latest_rate_limit = Some(rl);
                    }
                }

                lists.push(StarList {
                    id: node.id,
                    name: node.name,
                    description: node.description,
                    is_private: node.is_private,
                    repo_ids,
                });
            }

            on_progress(SyncProgress {
                phase: SyncPhase::FetchingLists,
                lists_loaded: lists.len(),
                lists_total: None,
                repos_loaded: 0,
                repos_total: None,
            });

            if data.viewer.lists.page_info.has_next_page {
                cursor = data.viewer.lists.page_info.end_cursor;
            } else {
                break;
            }
        }

        Ok((lists, latest_rate_limit, viewer_login))
    }

    async fn fetch_remaining_list_items(
        &self,
        list_id: &str,
        mut cursor: Option<String>,
    ) -> Result<(Vec<String>, Option<RateLimit>), GitHubError> {
        let mut repo_ids = Vec::new();
        let mut latest_rate_limit: Option<RateLimit> = None;

        while cursor.is_some() {
            let data: ListItemsPageData = self
                .execute(
                    FETCH_LIST_ITEMS_QUERY,
                    json!({ "listId": list_id, "itemsCursor": cursor }),
                )
                .await?;
            latest_rate_limit = Some(map_rate_limit(data.rate_limit));

            let Some(wrapper) = data.node else {
                break;
            };
            repo_ids.extend(
                wrapper
                    .items
                    .nodes
                    .into_iter()
                    .flatten()
                    .filter_map(|item| item.id),
            );
            if wrapper.items.page_info.has_next_page {
                cursor = wrapper.items.page_info.end_cursor;
            } else {
                break;
            }
        }

        Ok((repo_ids, latest_rate_limit))
    }

    async fn fetch_all_starred_repos<F>(
        &self,
        lists_count: usize,
        on_progress: &mut F,
    ) -> Result<(Vec<Repository>, Option<RateLimit>), GitHubError>
    where
        F: FnMut(SyncProgress) + Send,
    {
        let mut repos = Vec::new();
        let mut cursor: Option<String> = None;
        let mut latest_rate_limit: Option<RateLimit>;

        loop {
            let data: StarredReposData = self
                .execute(FETCH_STARRED_REPOS_QUERY, json!({ "reposCursor": cursor }))
                .await?;
            latest_rate_limit = Some(map_rate_limit(data.rate_limit));

            for edge in data.viewer.starred_repositories.edges.into_iter().flatten() {
                repos.push(Repository {
                    id: edge.node.id,
                    name_with_owner: edge.node.name_with_owner,
                    description: edge.node.description,
                    stargazer_count: edge.node.stargazer_count,
                    primary_language: edge.node.primary_language.map(|lang| lang.name),
                    updated_at: resolve_updated_at(edge.node.pushed_at, edge.node.updated_at),
                    starred_at: edge.starred_at,
                    url: edge.node.url,
                    topics: edge
                        .node
                        .repository_topics
                        .map(|conn| {
                            conn.nodes
                                .into_iter()
                                .flatten()
                                .map(|n| n.topic.name)
                                .collect()
                        })
                        .unwrap_or_default(),
                    list_ids: Vec::new(),
                });
            }

            on_progress(SyncProgress {
                phase: SyncPhase::FetchingRepos,
                lists_loaded: lists_count,
                lists_total: Some(lists_count),
                repos_loaded: repos.len(),
                repos_total: None,
            });

            if data.viewer.starred_repositories.page_info.has_next_page {
                cursor = data.viewer.starred_repositories.page_info.end_cursor;
            } else {
                break;
            }
        }

        Ok((repos, latest_rate_limit))
    }

    /// Fetches all repository IDs for a single Star List (fast targeted refresh after push).
    ///
    /// # Errors
    ///
    /// Returns [`GitHubError`] on network, HTTP, or GraphQL failures.
    pub async fn fetch_single_list_items(
        &self,
        list_id: &str,
    ) -> Result<(Vec<String>, Option<RateLimit>), GitHubError> {
        let mut repo_ids = Vec::new();
        let mut cursor: Option<String> = None;
        let mut latest_rate_limit: Option<RateLimit>;

        loop {
            let data: ListItemsPageData = self
                .execute(
                    FETCH_LIST_ITEMS_QUERY,
                    json!({ "listId": list_id, "itemsCursor": cursor }),
                )
                .await?;
            latest_rate_limit = Some(map_rate_limit(data.rate_limit));

            let Some(wrapper) = data.node else {
                break;
            };
            repo_ids.extend(
                wrapper
                    .items
                    .nodes
                    .into_iter()
                    .flatten()
                    .filter_map(|item| item.id),
            );
            if wrapper.items.page_info.has_next_page {
                cursor = wrapper.items.page_info.end_cursor;
            } else {
                break;
            }
        }

        Ok((repo_ids, latest_rate_limit))
    }

    /// Updates the complete set of Star Lists for a single repository item.
    ///
    /// Callers MUST pass all preserved Star List IDs for this repository to avoid removing it from
    /// other lists.
    ///
    /// # Errors
    ///
    /// Returns [`GitHubError`] on network, HTTP, or GraphQL failures.
    pub async fn update_user_lists_for_item(
        &self,
        item_id: &str,
        list_ids: &[String],
    ) -> Result<Vec<String>, GitHubError> {
        let data: UpdateUserListsData = self
            .execute(
                UPDATE_USER_LISTS_FOR_ITEM_MUTATION,
                json!({ "itemId": item_id, "listIds": list_ids }),
            )
            .await?;
        let updated = data
            .update_user_lists_for_item
            .map(|payload| payload.lists.into_iter().map(|l| l.id).collect())
            .unwrap_or_default();
        Ok(updated)
    }

    /// Creates a new GitHub Star List.
    ///
    /// # Errors
    ///
    /// Returns [`GitHubError`] on network, HTTP, or GraphQL failures.
    pub async fn create_user_list(
        &self,
        name: &str,
        description: Option<&str>,
        is_private: bool,
    ) -> Result<StarList, GitHubError> {
        let data: CreateUserListData = self
            .execute(
                CREATE_USER_LIST_MUTATION,
                json!({
                    "name": name,
                    "description": description.unwrap_or(""),
                    "isPrivate": is_private,
                }),
            )
            .await?;
        let node = data
            .create_user_list
            .and_then(|payload| payload.list)
            .ok_or(GitHubError::MissingData)?;
        Ok(StarList {
            id: node.id,
            name: node.name,
            description: node.description,
            is_private: node.is_private,
            repo_ids: Vec::new(),
        })
    }

    /// Updates an existing GitHub Star List's name, description, and privacy visibility.
    ///
    /// # Errors
    ///
    /// Returns [`GitHubError`] on network, HTTP, or GraphQL failures.
    pub async fn update_user_list(
        &self,
        list_id: &str,
        name: &str,
        description: Option<&str>,
        is_private: bool,
    ) -> Result<StarList, GitHubError> {
        let data: UpdateUserListData = self
            .execute(
                UPDATE_USER_LIST_MUTATION,
                json!({
                    "listId": list_id,
                    "name": name,
                    "description": description.unwrap_or(""),
                    "isPrivate": is_private,
                }),
            )
            .await?;
        let node = data
            .update_user_list
            .and_then(|payload| payload.list)
            .ok_or(GitHubError::MissingData)?;
        Ok(StarList {
            id: node.id,
            name: node.name,
            description: node.description,
            is_private: node.is_private,
            repo_ids: Vec::new(),
        })
    }

    /// Deletes a GitHub Star List (does not unstar any repositories).
    ///
    /// # Errors
    ///
    /// Returns [`GitHubError`] on network, HTTP, or GraphQL failures.
    pub async fn delete_user_list(&self, list_id: &str) -> Result<(), GitHubError> {
        let _data: DeleteUserListData = self
            .execute(DELETE_USER_LIST_MUTATION, json!({ "listId": list_id }))
            .await?;
        Ok(())
    }
}

fn resolve_updated_at(pushed_at: Option<String>, updated_at: String) -> String {
    pushed_at.filter(|ts| !ts.is_empty()).unwrap_or(updated_at)
}

fn map_rate_limit(dto: RateLimitDto) -> RateLimit {
    RateLimit {
        remaining: dto.remaining,
        limit: dto.limit,
        reset_at: dto.reset_at,
    }
}

/// Cross-references `lists` to populate `Repository::list_ids` for every starred repository.
pub fn attach_list_memberships(lists: &[StarList], repos: &mut [Repository]) {
    let mut memberships: HashMap<&str, Vec<String>> = HashMap::new();
    for list in lists {
        for repo_id in &list.repo_ids {
            memberships
                .entry(repo_id.as_str())
                .or_default()
                .push(list.id.clone());
        }
    }
    for repo in repos {
        if let Some(ids) = memberships.get(repo.id.as_str()) {
            repo.list_ids.clone_from(ids);
        } else {
            repo.list_ids.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attach_list_memberships_maps_single_multi_and_uncategorized_repos() {
        let lists = vec![
            StarList {
                id: "L1".to_owned(),
                name: "Rust".to_owned(),
                description: None,
                is_private: false,
                repo_ids: vec!["R1".to_owned(), "R2".to_owned()],
            },
            StarList {
                id: "L2".to_owned(),
                name: "TUI".to_owned(),
                description: None,
                is_private: false,
                repo_ids: vec!["R2".to_owned()],
            },
        ];
        let mut repos = vec![
            Repository {
                id: "R1".to_owned(),
                name_with_owner: "a/one".to_owned(),
                description: None,
                stargazer_count: 10,
                primary_language: None,
                updated_at: String::new(),
                starred_at: String::new(),
                url: String::new(),
                topics: Vec::new(),
                list_ids: Vec::new(),
            },
            Repository {
                id: "R2".to_owned(),
                name_with_owner: "b/two".to_owned(),
                description: None,
                stargazer_count: 20,
                primary_language: None,
                updated_at: String::new(),
                starred_at: String::new(),
                url: String::new(),
                topics: Vec::new(),
                list_ids: Vec::new(),
            },
            Repository {
                id: "R3".to_owned(),
                name_with_owner: "c/three".to_owned(),
                description: None,
                stargazer_count: 30,
                primary_language: None,
                updated_at: String::new(),
                starred_at: String::new(),
                url: String::new(),
                topics: Vec::new(),
                list_ids: Vec::new(),
            },
        ];

        attach_list_memberships(&lists, &mut repos);

        assert_eq!(repos[0].list_ids, vec!["L1"]);
        assert_eq!(repos[1].list_ids, vec!["L1", "L2"]);
        assert_eq!(repos[2].list_ids, Vec::<String>::new());
    }

    #[test]
    fn resolve_updated_at_prefers_pushed_at_and_falls_back_to_updated_at() {
        assert_eq!(
            resolve_updated_at(
                Some("2024-03-15T10:00:00Z".to_owned()),
                "2026-12-20T00:00:00Z".to_owned()
            ),
            "2024-03-15T10:00:00Z"
        );
        assert_eq!(
            resolve_updated_at(None, "2026-12-20T00:00:00Z".to_owned()),
            "2026-12-20T00:00:00Z"
        );
        assert_eq!(
            resolve_updated_at(Some(String::new()), "2026-12-20T00:00:00Z".to_owned()),
            "2026-12-20T00:00:00Z"
        );
    }

    #[test]
    fn repository_node_dto_deserializes_pushed_at_present_and_null() -> Result<(), serde_json::Error>
    {
        let with_push: crate::github::queries::RepositoryNodeDto = serde_json::from_value(json!({
            "id": "R1",
            "nameWithOwner": "owner/repo",
            "description": null,
            "stargazerCount": 42,
            "pushedAt": "2024-03-15T10:00:00Z",
            "updatedAt": "2026-12-20T00:00:00Z",
            "url": "https://github.com/owner/repo",
            "primaryLanguage": null,
            "repositoryTopics": null
        }))?;
        assert_eq!(
            resolve_updated_at(with_push.pushed_at, with_push.updated_at),
            "2024-03-15T10:00:00Z"
        );

        let empty_repo: crate::github::queries::RepositoryNodeDto =
            serde_json::from_value(json!({
                "id": "R2",
                "nameWithOwner": "owner/empty",
                "description": null,
                "stargazerCount": 0,
                "pushedAt": null,
                "updatedAt": "2026-12-20T00:00:00Z",
                "url": "https://github.com/owner/empty",
                "primaryLanguage": null,
                "repositoryTopics": null
            }))?;
        assert_eq!(
            resolve_updated_at(empty_repo.pushed_at, empty_repo.updated_at),
            "2026-12-20T00:00:00Z"
        );
        Ok(())
    }
}

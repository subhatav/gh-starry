use serde::{Deserialize, Serialize};

pub const FETCH_VIEWER_LOGIN_QUERY: &str = r"
query FetchViewerLogin {
  viewer {
    login
  }
}
";

pub const FETCH_USER_LISTS_QUERY: &str = r"
query FetchUserLists($listsCursor: String) {
  rateLimit {
    remaining
    limit
    resetAt
  }
  viewer {
    login
    lists(first: 100, after: $listsCursor) {
      pageInfo {
        hasNextPage
        endCursor
      }
      nodes {
        id
        name
        description
        isPrivate
        items(first: 100) {
          pageInfo {
            hasNextPage
            endCursor
          }
          nodes {
            ... on Repository {
              id
            }
          }
        }
      }
    }
  }
}
";

pub const FETCH_LIST_ITEMS_QUERY: &str = r"
query FetchListItems($listId: ID!, $itemsCursor: String) {
  rateLimit {
    remaining
    limit
    resetAt
  }
  node(id: $listId) {
    ... on UserList {
      items(first: 100, after: $itemsCursor) {
        pageInfo {
          hasNextPage
          endCursor
        }
        nodes {
          ... on Repository {
            id
          }
        }
      }
    }
  }
}
";

pub const FETCH_STARRED_REPOS_QUERY: &str = r"
query FetchStarredRepos($reposCursor: String) {
  rateLimit {
    remaining
    limit
    resetAt
  }
  viewer {
    starredRepositories(first: 100, after: $reposCursor, orderBy: { field: STARRED_AT, direction: DESC }) {
      pageInfo {
        hasNextPage
        endCursor
      }
      edges {
        starredAt
        node {
          id
          nameWithOwner
          description
          stargazerCount
          pushedAt
          updatedAt
          url
          primaryLanguage {
            name
          }
          repositoryTopics(first: 10) {
            nodes {
              topic {
                name
              }
            }
          }
        }
      }
    }
  }
}
";

pub const UPDATE_USER_LISTS_FOR_ITEM_MUTATION: &str = r"
mutation UpdateUserListsForItem($itemId: ID!, $listIds: [ID!]!) {
  updateUserListsForItem(input: { itemId: $itemId, listIds: $listIds }) {
    item {
      ... on Repository {
        id
      }
    }
    lists {
      id
      name
    }
  }
}
";

pub const CREATE_USER_LIST_MUTATION: &str = r"
mutation CreateUserList($name: String!, $description: String, $isPrivate: Boolean!) {
  createUserList(input: { name: $name, description: $description, isPrivate: $isPrivate }) {
    list {
      id
      name
      description
      isPrivate
    }
  }
}
";

pub const UPDATE_USER_LIST_MUTATION: &str = r"
mutation UpdateUserList($listId: ID!, $name: String!, $description: String, $isPrivate: Boolean!) {
  updateUserList(input: { listId: $listId, name: $name, description: $description, isPrivate: $isPrivate }) {
    list {
      id
      name
      description
      isPrivate
    }
  }
}
";

pub const DELETE_USER_LIST_MUTATION: &str = r"
mutation DeleteUserList($listId: ID!) {
  deleteUserList(input: { listId: $listId }) {
    user {
      id
    }
  }
}
";

#[derive(Debug, Serialize)]
pub struct GraphQlRequest<'a, V: Serialize> {
    pub query: &'a str,
    pub variables: V,
}

#[derive(Debug, Deserialize)]
pub struct GraphQlResponse<T> {
    pub data: Option<T>,
    pub errors: Option<Vec<GraphQlErrorItem>>,
}

#[derive(Debug, Deserialize)]
pub struct GraphQlErrorItem {
    pub message: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RateLimitDto {
    pub remaining: u32,
    pub limit: u32,
    pub reset_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageInfoDto {
    pub has_next_page: bool,
    pub end_cursor: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserListsData {
    pub rate_limit: RateLimitDto,
    pub viewer: ViewerListsDto,
}

#[derive(Debug, Deserialize)]
pub struct ViewerLoginData {
    pub viewer: ViewerLoginDto,
}

#[derive(Debug, Deserialize)]
pub struct ViewerLoginDto {
    pub login: String,
}

#[derive(Debug, Deserialize)]
pub struct ViewerListsDto {
    pub login: Option<String>,
    pub lists: ListsConnectionDto,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListsConnectionDto {
    pub page_info: PageInfoDto,
    pub nodes: Vec<Option<UserListNodeDto>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserListNodeDto {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    #[serde(default)]
    pub is_private: bool,
    pub items: ListItemsConnectionDto,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListItemsConnectionDto {
    pub page_info: PageInfoDto,
    pub nodes: Vec<Option<ListItemNodeDto>>,
}

#[derive(Debug, Deserialize)]
pub struct ListItemNodeDto {
    pub id: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListItemsPageData {
    pub rate_limit: RateLimitDto,
    pub node: Option<ListItemsNodeWrapperDto>,
}

#[derive(Debug, Deserialize)]
pub struct ListItemsNodeWrapperDto {
    pub items: ListItemsConnectionDto,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StarredReposData {
    pub rate_limit: RateLimitDto,
    pub viewer: ViewerStarredDto,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewerStarredDto {
    pub starred_repositories: StarredConnectionDto,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StarredConnectionDto {
    pub page_info: PageInfoDto,
    pub edges: Vec<Option<StarredEdgeDto>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StarredEdgeDto {
    pub starred_at: String,
    pub node: RepositoryNodeDto,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryNodeDto {
    pub id: String,
    pub name_with_owner: String,
    pub description: Option<String>,
    pub stargazer_count: u64,
    pub pushed_at: Option<String>,
    pub updated_at: String,
    pub url: String,
    pub primary_language: Option<LanguageDto>,
    pub repository_topics: Option<RepoTopicsConnectionDto>,
}

#[derive(Debug, Deserialize)]
pub struct RepoTopicsConnectionDto {
    pub nodes: Vec<Option<RepoTopicNodeDto>>,
}

#[derive(Debug, Deserialize)]
pub struct RepoTopicNodeDto {
    pub topic: TopicNameDto,
}

#[derive(Debug, Deserialize)]
pub struct TopicNameDto {
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct LanguageDto {
    pub name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserListsData {
    pub update_user_lists_for_item: Option<UpdateUserListsPayloadDto>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserListsPayloadDto {
    pub lists: Vec<UpdatedListRefDto>,
}

#[derive(Debug, Deserialize)]
pub struct UpdatedListRefDto {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserListData {
    pub create_user_list: Option<MutatedListPayloadDto>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserListData {
    pub update_user_list: Option<MutatedListPayloadDto>,
}

#[derive(Debug, Deserialize)]
pub struct MutatedListPayloadDto {
    pub list: Option<MutatedListNodeDto>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MutatedListNodeDto {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    #[serde(default)]
    pub is_private: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteUserListData {
    pub delete_user_list: Option<DeleteUserListPayloadDto>,
}

#[derive(Debug, Deserialize)]
pub struct DeleteUserListPayloadDto {
    pub user: Option<DeletedListUserDto>,
}

#[derive(Debug, Deserialize)]
pub struct DeletedListUserDto {
    pub id: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserializes_viewer_login_response() {
        let json = r#"{ "data": { "viewer": { "login": "octocat" } } }"#;
        let parsed: Result<GraphQlResponse<ViewerLoginData>, _> = serde_json::from_str(json);
        assert!(parsed.is_ok());
        if let Ok(resp) = parsed
            && let Some(data) = resp.data
        {
            assert_eq!(data.viewer.login, "octocat");
        }
    }

    #[test]
    fn deserializes_create_and_update_user_list_responses() {
        let create_json = r#"{
            "data": {
                "createUserList": {
                    "list": { "id": "UL_1", "name": "Rust TUI", "description": "Tools", "isPrivate": true }
                }
            }
        }"#;
        let parsed: Result<GraphQlResponse<CreateUserListData>, _> =
            serde_json::from_str(create_json);
        assert!(parsed.is_ok());
        if let Ok(resp) = parsed
            && let Some(data) = resp.data
            && let Some(payload) = data.create_user_list
            && let Some(list) = payload.list
        {
            assert_eq!(list.id, "UL_1");
            assert_eq!(list.name, "Rust TUI");
            assert_eq!(list.description.as_deref(), Some("Tools"));
            assert!(list.is_private);
        }
    }

    #[test]
    fn deserializes_starred_repos_with_null_metadata() {
        let json = r#"{
            "data": {
                "rateLimit": { "remaining": 4999, "limit": 5000, "resetAt": "2026-12-20T18:00:00Z" },
                "viewer": {
                    "starredRepositories": {
                        "pageInfo": { "hasNextPage": false, "endCursor": null },
                        "edges": [
                            {
                                "starredAt": "2026-12-01T00:00:00Z",
                                "node": {
                                    "id": "R_1",
                                    "nameWithOwner": "owner/repo",
                                    "description": null,
                                    "stargazerCount": 42,
                                    "updatedAt": "2026-12-19T00:00:00Z",
                                    "url": "https://github.com/owner/repo",
                                    "primaryLanguage": null
                                }
                            }
                        ]
                    }
                }
            }
        }"#;
        let parsed: Result<GraphQlResponse<StarredReposData>, _> = serde_json::from_str(json);
        assert!(parsed.is_ok());
        if let Ok(resp) = parsed {
            assert!(resp.errors.is_none());
            if let Some(data) = resp.data {
                assert_eq!(data.rate_limit.remaining, 4999);
                assert_eq!(data.viewer.starred_repositories.edges.len(), 1);
            }
        }
    }
}

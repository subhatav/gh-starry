# GraphQL Contracts: GitHub API v4

**Feature**: `001-foundation-sync-tui` | **Date**: 2026-12-20

Endpoint: `POST https://api.github.com/graphql`
Headers:
- `Authorization: Bearer <token>`
- `User-Agent: gh-starry/<version>`
- `Content-Type: application/json`

## 1. Fetch Star Lists (Paginated)

```graphql
query FetchUserLists($listsCursor: String) {
  rateLimit {
    remaining
    limit
    resetAt
  }
  viewer {
    lists(first: 100, after: $listsCursor) {
      pageInfo {
        hasNextPage
        endCursor
      }
      nodes {
        id
        name
        description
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
```

When a list has `items.pageInfo.hasNextPage == true`, paginate remaining items for that list via:

```graphql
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
```

## 2. Fetch Starred Repositories (Paginated)

```graphql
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
          updatedAt
          url
          primaryLanguage {
            name
          }
        }
      }
    }
  }
}
```

## 3. Verification Spike Mutation (`tests/order_spike.rs` only)

Used strictly in the `#[ignore]` verification spike to test LIFO vs FIFO ordering and pacing delay:

```graphql
mutation UpdateUserListsForItem($itemId: ID!, $listIds: [ID!]!) {
  updateUserListsForItem(input: { itemId: $itemId, listIds: $listIds }) {
    item {
      ... on Repository {
        id
      }
    }
    userLists {
      id
      name
    }
  }
}
```

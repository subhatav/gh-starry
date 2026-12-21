# GraphQL Mutation Contracts: GitHub API v4

**Feature**: `002-list-crud-organization` | **Date**: 2026-12-20

Endpoint: `POST https://api.github.com/graphql`

## 1. Create Star List

```graphql
mutation CreateUserList($name: String!) {
  createUserList(input: { name: $name, isPrivate: false }) {
    list {
      id
      name
      description
    }
  }
}
```

## 2. Rename Star List

```graphql
mutation UpdateUserList($listId: ID!, $name: String!) {
  updateUserList(input: { listId: $listId, name: $name }) {
    list {
      id
      name
      description
    }
  }
}
```

## 3. Delete Star List

```graphql
mutation DeleteUserList($listId: ID!) {
  deleteUserList(input: { listId: $listId }) {
    user {
      id
    }
  }
}
```

## 4. Update Repository Star List Memberships (Already Verified in Feature 001)

```graphql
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
```

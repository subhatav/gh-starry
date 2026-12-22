# Data Model: Updated Column Date Accuracy & Repo Re-ordering Indicator UX

**Feature**: `specs/014-updated-column-order-indicator/spec.md`
**Date**: 2026-12-22

## Entities & Changes

### 1. `RepositoryNodeDto` (`src/github/queries.rs`)

- **Added field**: `pub pushed_at: Option<String>` (mapped from GraphQL `pushedAt`, nullable for empty repositories).
- **Existing field retained**: `pub updated_at: String` (mapped from GraphQL `updatedAt`, used as fallback).

### 2. `Repository` (`src/domain/models.rs`)

- **Unchanged schema**: `pub updated_at: String`.
- **Mapping rule** (`src/github/client.rs`):
  - If `pushed_at` is `Some(ts)` and `!ts.is_empty()` → `updated_at = ts`
  - Otherwise → `updated_at = node.updated_at`

### 3. `ListOrderState` (`src/domain/sort.rs`)

- **Existing variants unchanged**: `GitHubOrder`, `GitHubOrderReversed`, `Sorted { mode, reversed }`, `Custom { reversed }`.
- **New pure helper**: `pub const fn compact_badge(self) -> Option<&'static str>`
  - Returns `None` for `GitHubOrder`.
  - Returns compact human-readable badge strings for all non-default states.

### 4. State Transitions (`src/app/update.rs`)

- **`move_selected_repo`**:
  - Calls `set_staged_order(state, &list.id, &list.repo_ids, order)`.
  - If `state.is_list_dirty(&list.id)` → `state.list_orders.insert(list.id.clone(), ListOrderState::Custom { reversed: false })`.
  - Else → `state.list_orders.remove(&list.id)` (reverts to `ListOrderState::GitHubOrder`).
- **`reverse_active_list_order`**:
  - When reversing a user list's order results in `!state.is_list_dirty(&list.id)` and `next_order` was `Custom` (or matches synced order), ensure `state.list_orders.remove(&list.id)` reverts to `GitHubOrder`.
- **`reset_active_list_order`** (`z`):
  - Unchanged: removes `list.id` from both `staged_orders` and `list_orders`.

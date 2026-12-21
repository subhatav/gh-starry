# Research: Sorting and Reordering Star Lists on GitHub.com

**Feature**: `003-sort-reorder-push` | **Date**: 2026-12-20

## 1. Minimal-Diff Algorithm Under Verified FIFO Append-to-End Semantics

- **Decision**: Because Feature 001's empirical spike (`order-spike-findings.md`) confirmed that
  GitHub GraphQL `UserList.items` returns items in **FIFO** order (removing and re-adding an item
  moves it to the **end** of `UserList.items`), `plan_minimal_reorder(current, target)` finds the
  longest **prefix** of `target` that appears as a **subsequence** of `current`:
  - Walk `current` with a pointer `k = 0` into `target`; whenever `current[i] == target[k]`,
    increment `k`.
  - The first `k` items `target[0..k]` are already in the exact relative order at the front (once
    all remaining items are moved to the end).
  - The minimal set of items to remove and re-add is `target[k..]` in **forward** order!
  - Total API calls = `2 * (target.len() - k)`.
- **Rationale**:
  - Proven optimal for move-to-back operations: every item in `target[k..]` must be moved to the
    back because `target[k]` appeared *before* `target[k-1]` in `current` (or `k == 0`), so no
    prefix longer than `k` can remain untouched.
  - O(N) time and O(N) space, 100% deterministic, and trivially verifiable via simulation tests.
- **Alternatives considered**:
  - Longest Common Subsequence (LCS) of arbitrary slice: Invalid for move-to-back because an
    untouched item cannot stay *after* an item that was moved to the back.

## 2. Pacing Delay & Targeted Single-List Re-Fetch

- **Decision**: Use `250ms` default pacing delay between sequential `updateUserListsForItem`
  mutations (conservative margin above the empirically verified `100ms` deterministic floor). After
  push completion or mid-push failure, call `GitHubClient::fetch_single_list_items(list_id)` using
  the existing `FETCH_LIST_ITEMS_QUERY` (`node(id: $listId)`) instead of `fetch_all()`.
- **Rationale**: Avoids the 30–40s full account sync latency observed in the spike while ensuring
  the mutated Star List's in-memory `repo_ids` and `rate_limit` are 100% truthful.
- **Alternatives considered**:
  - Full `fetch_all()` after push: ~35s wait on large accounts.

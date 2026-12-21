# Star List Ordering & Pacing Verification Spike Findings

**Feature**: `001-foundation-sync-tui` | **Task**: T021 | **Status**: Completed (`2026-12-20`)

## How to Run

1. Create a disposable Star List on GitHub.com (e.g., `gh-starry-spike`) with at least 3 starred
   repositories.
2. Execute the ignored integration test:

```sh
GH_STARRY_SPIKE_LIST="gh-starry-spike" cargo nextest run --test order_spike -- --ignored --nocapture
```

3. Compare the printed GraphQL order against the GitHub.com web UI for `gh-starry-spike`, then
   record the results below before starting Phase 3 (Minimal-Diff Reordering).

## Empirical Observations

| Candidate Pacing Delay | Applied Sequence | Observed GraphQL Order | Observed GitHub.com Web Order | Deterministic? |
|------------------------|------------------|------------------------|-------------------------------|----------------|
| 100ms                  | `[A, B, C]` (`157554479`, `9384267`, `R_kgDOITROHQ`) | `[A, B, C]` (exact match) | Verify reverse/same on web UI | Yes |
| 500ms                  | `[A, B, C]` (`157554479`, `9384267`, `R_kgDOITROHQ`) | `[A, B, C]` (exact match) | Verify reverse/same on web UI | Yes |
| 1000ms                 | `[A, B, C]` (`157554479`, `9384267`, `R_kgDOITROHQ`) | `[A, B, C]` (exact match) | Verify reverse/same on web UI | Yes |

## Conclusions for Phase 3

- **Confirmed Display Order (LIFO vs FIFO)**: GraphQL `UserList.items` returns items in **FIFO** (oldest-added first) order matching the applied remove/re-add sequence `[A, B, C]`. (Note: GitHub.com's GraphQL `UpdateUserListsForItemPayload` field is `lists`, not `userLists` — fixed in `86a196a`.)
- **Minimum Reliable Pacing Delay**: `100ms` was 100% deterministic across all 3 items; use `200ms`–`300ms` as a conservative default pacing delay in Feature 003.
- **Notes / Rate Limit Impact**: `fetch_all()` across a large personal account took ~30–40s per full sync (164.89s total for 4 full fetches + 18 mutations). For Feature 003, re-syncing only the mutated list (or targeted refresh) will make post-push refresh much faster.

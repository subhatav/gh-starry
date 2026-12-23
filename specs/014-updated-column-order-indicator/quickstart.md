# Quickstart & Validation Guide: Updated Column Date Accuracy & Repo Re-ordering Indicator UX

**Feature**: `specs/014-updated-column-order-indicator/spec.md`

## Automated Quality Gates

Run all four constitutional quality gates from the repository root:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo machete
```

## Validation Scenarios

1. **Updated Column Accuracy (US1)**:
   - Unit test in `src/github/client.rs` (or `queries.rs`): deserialize a `RepositoryNodeDto` with `pushedAt: Some("2024-03-15T10:00:00Z")` and `updatedAt: "2026-12-20T00:00:00Z"` → verify mapped `Repository.updated_at == "2024-03-15T10:00:00Z"`.
   - Unit test fallback: deserialize with `pushedAt: None` and `updatedAt: "2026-12-20T00:00:00Z"` → verify mapped `Repository.updated_at == "2026-12-20T00:00:00Z"`.
2. **Self-Correcting Manual Reorder (US2)**:
   - Unit test in `src/app/update.rs`: move repo 0 down (`MoveRepoDown`) → verify `is_list_dirty` is `true` and `active_list_order_state()` is `ListOrderState::Custom { reversed: false }`.
   - Immediately move repo 1 up (`MoveRepoUp`) → verify `is_list_dirty` is `false` and `active_list_order_state()` is `ListOrderState::GitHubOrder`.
3. **Repos Pane Top Border & Bottom-Left Badges (US3)**:
   - Unit tests in `src/ui/repos_pane.rs`:
     - Default `GitHubOrder`, no filter, no selection → top border has only `[List] (N)` (and pagination if needed); bottom border has no order/filter/selection text.
     - Sorted (`Stars`) or unsaved `Custom` → top border still has only `[List] (N)`; bottom-left border shows `Stars ↓` or `Custom *unsaved`.
     - Active filter and/or selection → rendered on bottom-left border, absent from top border.

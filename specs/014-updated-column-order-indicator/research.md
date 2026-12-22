# Research: Updated Column Date Accuracy & Repo Re-ordering Indicator UX

**Feature**: `specs/014-updated-column-order-indicator/spec.md`
**Date**: 2026-12-22

## 1. GitHub `pushedAt` vs `updatedAt`

- **Decision**: Query both `pushedAt` (`Option<String>`) and `updatedAt` (`String`) in `FETCH_STARRED_REPOS_QUERY` (`src/github/queries.rs`), and populate `Repository.updated_at` in `src/github/client.rs` using `edge.node.pushed_at.unwrap_or(edge.node.updated_at)` (falling back to `updated_at` when `pushed_at` is `None` or empty).
- **Rationale**: GitHub.com's Stars page and repository lists display `pushedAt` (last git push) as the "Updated" date. `updatedAt` changes on non-code events (new stars, issues, metadata edits), which caused dormant repositories to display misleadingly recent dates. Keeping the domain field name `Repository.updated_at` ensures all downstream consumers — Repos pane `Updated` column, `SortMode::Updated`, Repo Details modal, and JSON/Markdown exports — automatically receive the accurate timestamp with zero schema churn.
- **Alternatives considered**:
  - Adding a separate `pushed_at` field to `Repository` and updating every UI/sort/export callsite: unnecessary churn since the app only displays one "Updated" timestamp and always wants GitHub.com's "Updated" semantics.

## 2. Self-Correcting `ListOrderState` on Manual Reorder

- **Decision**: In `move_selected_repo` (`src/app/update.rs`), after calling `set_staged_order(state, &list.id, &list.repo_ids, order)`, check whether `state.is_list_dirty(&list.id)`. If dirty, insert `ListOrderState::Custom { reversed: false }`; if not dirty (the manual move restored `list.repo_ids`), remove `&list.id` from `state.list_orders` so it reverts to `ListOrderState::GitHubOrder`. Also verify `reverse_active_list_order` (`src/app/update.rs`): when reversing a staged/custom order produces a sequence equal to `list.repo_ids`, remove `&list.id` from `state.list_orders` as well.
- **Rationale**: `set_staged_order` already removes `list.id` from `state.staged_orders` when `new_order == synced_order`. The bug was that `move_selected_repo` unconditionally inserted `ListOrderState::Custom { reversed: false }` afterward. Aligning `list_orders` with `is_list_dirty` guarantees that moving `repoA` down and back up restores `GitHubOrder` with zero extra keypresses.
- **Alternatives considered**:
  - Comparing orders inside `ListOrderState::label()` at render time: violates TEA separation of concerns by leaking state-consistency logic into the view layer.

## 3. Repos Pane Top Border & Bottom-Left Status Badges

- **Decision**:
  - Add a compact badge method `ListOrderState::compact_badge(self) -> Option<&'static str>` in `src/domain/sort.rs`:
    - `GitHubOrder` → `None` (hidden)
    - `GitHubOrderReversed` → `Some("GitHub ↑")`
    - `Sorted { mode: Stars, reversed: false }` → `Some("Stars ↓")`, `reversed: true` → `Some("Stars ↑")`
    - `Sorted { mode: Updated, reversed: false }` → `Some("Updated ↓")`, `reversed: true` → `Some("Updated ↑")`
    - `Sorted { mode: Name, reversed: false }` → `Some("Name A→Z")`, `reversed: true` → `Some("Name Z→A")`
    - `Sorted { mode: Language, reversed: false }` → `Some("Lang A→Z")`, `reversed: true` → `Some("Lang Z→A")`
    - `Sorted { mode: StarredAt, reversed: false }` → `Some("Starred ↓")`, `reversed: true` → `Some("Starred ↑")`
    - `Custom { reversed: false }` → `Some("Custom")`, `reversed: true` → `Some("Custom ↑")`
  - In `src/ui/repos_pane.rs`:
    - **Top border**: strictly `" All Stars (N) "`, `" Uncategorized (N) "`, or `" [List] (N) "` on top-left, plus right-aligned pagination indicator on top-right when applicable.
    - **Bottom-left border**: assemble active badges in order — compact order badge (with `*unsaved` appended when `is_list_dirty` is true, e.g. `Custom *unsaved` or `Stars ↓ *unsaved`), filter badge (`[/query]` or `[/query_]`), and selection count (`[N selected]`) — joined by spaces and rendered via `block.title_bottom(Line::from(format!(" {badges} ")).left_aligned())` ONLY when at least one badge is non-empty.
- **Rationale**: Ratatui's `Block::title_bottom` natively supports bottom-left border titles with zero extra vertical layout rows. Keeping the top border strictly for list name, count, and pagination maximizes horizontal breathing room and eliminates visual noise during default browsing.
- **Alternatives considered**:
  - Adding a dedicated status row inside the table area: wastes 1 row of vertical space for repos.

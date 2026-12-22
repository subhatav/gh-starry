# Research: Unified Star List Create/Edit & Details Modals and Compact Resizable Repo Detail Modal

## 1. GitHub GraphQL `createUserList` Mutation Input

- **Decision**: Extend `CREATE_USER_LIST_MUTATION` in `src/github/queries.rs` and `GitHubClient::create_user_list` in `src/github/client.rs` to accept `$name: String!`, `$description: String`, and `$isPrivate: Boolean!`, passing `description: description.unwrap_or("")` (or omitting when `None`) and `isPrivate: is_private` in `CreateUserListInput`.
- **Rationale**: Matches `UPDATE_USER_LIST_MUTATION` (`updateUserList`) already implemented in `src/github/queries.rs` and `src/github/client.rs`, ensuring creating a list supports all three fields in a single round-trip with zero extra API calls.
- **Alternatives considered**: Creating the list with name only and chaining `updateUserList` — rejected because it doubles API calls, consumes extra rate-limit points, and introduces partial-failure states.

## 2. Unified Create / Edit Star List Form (DRY)

- **Decision**: Replace separate `ModalState::CreateList` and `ModalState::EditList` variants with a single `ModalState::ListForm { mode: ListFormMode, name, description, is_private, focused_field: ListFormField, error }` where `ListFormMode` is `Create` or `Edit { list_id: String }`.
- **Rationale**: Enforces 100% shared rendering (`render_list_form_modal`), shared keybinding dispatch in `src/main.rs`, and shared pure state transitions in `src/app/modal_update.rs` (typing, backspace, `Tab`/`Shift+Tab`/`Up`/`Down` field focus cycling, `Space` privacy toggle, and non-empty name validation). Only the modal title, submit hint, and emitted `Effect` (`CreateList` vs `UpdateList`) differ by `mode`.
- **Alternatives considered**: Keeping two `ModalState` variants and calling a shared render helper — rejected because it still duplicates keybinding arms in `src/main.rs` and input-handling arms in `src/app/modal_update.rs`.

## 3. List Details Modal & Focus-Aware `i` / `Enter`

- **Decision**: Add `ModalState::ListDetail { scroll: u16 }` and make `i` and `Enter` dispatch `Action::OpenListDetail` when `state.focus == PaneFocus::Lists` and `Action::OpenRepoDetail` when `state.focus == PaneFocus::Repos`. For the virtual "All Starred" entry (`SidebarEntry::AllStarred`), display a concise read-only summary: name `"All Starred"`, description `"All your starred GitHub repositories"`, and total starred repo count (`state.repositories.len()`). For a user-created Star List, display full name, full description (or muted `"No description"`), privacy badge (`Public` / `Private`), and repo count (`list.repo_ids.len()`).
- **Rationale**: Gives consistent `i`/`Enter` ergonomics across both panes, resolves sidebar truncation, and keeps `view()` zero-allocation where possible using borrowed `&str` slices from `AppState`.
- **Alternatives considered**: Making `i`/`Enter` a no-op on "All Starred" — rejected during clarification (Option A selected).

## 4. Compact Default & Independent Interactive Resizing for Repo Details Modal

- **Decision**:
  - Replace the single `detail_modal_size_pct` (70%) with independent width/height sizing:
    - Default width: **58%** of terminal width (within the 55–60% target).
    - Default height: **content-fit** — computed from wrapped line count + 3 rows (borders + pinned footer), clamped between a readable minimum (e.g., 10 rows or terminal height) and a sensible default cap (e.g., 65% of terminal height).
    - Interactive overrides: `[` / `]` adjusts width by ±5% (clamped to `[35%, 95%]` and terminal bounds); `-` / `+` (and `=`) adjusts height by ±5% (clamped to `[25%, 95%]` and terminal bounds); `0` resets both width and height to the compact default (`None` height override = content-fit, `58%` width).
    - Closing the modal resets width/height overrides to the compact default (or `0` resets while open).
  - Remove the topics rendering block from `build_repo_detail_lines` in `src/ui/modal.rs`.
- **Rationale**: 58% width with content-fit height removes the oversized empty space of the old 70%×70% modal, while independent `[`/`]` and `-`/`+` shortcuts never conflict with `j`/`k` scrolling or `q`/`Esc` dismissal and work reliably on every terminal.
- **Alternatives considered**: Single uniform scale factor — rejected because users often want to widen a modal for long URLs/lines without growing height unnecessarily, or grow height for long descriptions without widening.

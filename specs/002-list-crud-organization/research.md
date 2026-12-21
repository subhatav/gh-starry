# Research: Star List CRUD and Multi-List Repo Organization

**Feature**: `002-list-crud-organization` | **Date**: 2026-12-20

## 1. GitHub GraphQL v4 Star List Mutations

- **Decision**: Implement `createUserList`, `updateUserList`, `deleteUserList`, and reuse the
  verified `updateUserListsForItem` mutation (which returns `lists { id name }`, confirmed during
  Feature 001's live spike).
- **Rationale**:
  - `createUserList(input: { name, description, isPrivate: false })` returns `list { id name description }`.
  - `updateUserList(input: { listId, name })` returns `list { id name description }`.
  - `deleteUserList(input: { listId })` returns `user { id }` (or `clientMutationId`) and deletes
    only the list, never unstarring repositories.
  - Updating `AppState` directly from mutation responses avoids a slow 30–40s full `fetch_all()`
    after every single list edit (a key finding from Feature 001's live spike).
- **Alternatives considered**:
  - Full `fetch_all()` after every mutation: Too slow on large personal accounts (~30–40s per sync).

## 2. Tri-State Batch Membership Semantics

- **Decision**: When `ManageLists` opens for `N >= 1` repositories, compute each Star List's
  initial `TriState`:
  - `Checked`: all `N` selected repos currently belong to this list.
  - `Unchecked`: zero of the `N` selected repos currently belong to this list.
  - `Indeterminate`: some (1..N-1) selected repos belong to this list.
  Pressing `Space` cycles: `Indeterminate -> Checked`, `Checked -> Unchecked`, `Unchecked -> Checked`.
  On confirm (`Enter`), for each selected repo `r`, compute `final_list_ids` by starting from
  `r.list_ids`, adding every `Checked` list (if absent), removing every `Unchecked` list, and
  leaving every `Indeterminate` list untouched. Skip calling GitHub for any repo whose
  `final_list_ids` is unchanged.
- **Rationale**: Strictly preserves untouched memberships across heterogeneous multi-selections
  (Constitution Principle IV) and minimizes API calls.
- **Alternatives considered**:
  - Overwriting all selected repos with a single flat checkbox set: Accidentally wipes unique list
    memberships on individual repos.

## 3. Modal Input Isolation & Toast Notifications

- **Decision**: Represent modals as a single `ModalState` enum inside `AppState` and route all key
  events through modal-specific `Action` variants when `state.modal != ModalState::None`. Store a
  transient `Option<Toast>` in `AppState` (`Info`, `Success`, `Error`) rendered in the bottom status
  area.
- **Rationale**: Preserves 100% pure Elm-style testability (`update(&mut AppState, Action) ->
  Vec<Effect>`) with zero terminal dependency (Constitution Principle III).
- **Alternatives considered**:
  - Separate stateful widget structs owning key handling: Breaks pure TEA and makes modal logic
    harder to unit-test.

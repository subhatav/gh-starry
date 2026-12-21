# Research: Onboarding & In-App GitHub Token / Account Switcher

**Feature**: `005-onboarding-account-switcher` | **Date**: 2026-12-21

## 1. Non-Failing Startup & Dynamic In-Memory Client Replacement

- **Decision**: In `src/main.rs`, hold `client: Option<GitHubClient>`. On startup, call
  `resolve_token()` and `GitHubClient::new(&token)`. If a valid token is resolved, store
  `Some(client)` and dispatch initial `Action::Refresh`. If no token is available, store `None`
  and initialize `AppState` with `ModalState::AccountAuth { is_onboarding: true, .. }`. When
  `Effect::ValidateToken { token }` succeeds, `src/main.rs` constructs the new `GitHubClient` in
  memory, sends `Action::AccountAuthSucceeded { login }` to `update()`, and replaces `client` with
  `Some(new_client)` before dispatching the returned `Effect::FetchAll`.
- **Rationale**: Keeps `AppState` and `update()` 100% pure (no `GitHubClient` inside `AppState`,
  no token stored in `AppState` after validation), prevents tokens from leaking into debug logs,
  and guarantees zero disk persistence (Constitution Principles II & III).

## 2. Token Validation & `@username` Discovery

- **Decision**: Add `FETCH_VIEWER_LOGIN_QUERY` (`query { viewer { login } }`) for fast in-modal
  validation (`GitHubClient::fetch_viewer_login()`), AND add `login` to `FETCH_USER_LISTS_QUERY`'s
  `viewer { login lists(...) }` so env/`gh`-authenticated sessions display `@username` on initial
  sync with zero extra round-trips.
- **Rationale**: Minimal GraphQL cost (1 point), works for both classic and fine-grained PATs, and
  returns an immediate HTTP 401 / GraphQL error on invalid tokens.

## 3. Masked Input & Dirty-Order Warning

- **Decision**: Render the token input field in `ModalState::AccountAuth` using
  `"*".repeat(input.chars().count())`. When `A` is pressed while `state.has_dirty_orders()` is
  true, populate `dirty_warning: Some(state.staged_orders.len())` and render a prominent red
  warning banner inside the modal stating that switching accounts will discard `N` unpushed list
  order(s).
- **Rationale**: Never echoes secrets to the terminal, never writes tokens to disk, and gives an
  unmistakable warning before discarding local reorders.

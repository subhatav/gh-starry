# Data Model: Onboarding & In-App GitHub Token / Account Switcher

**Feature**: `005-onboarding-account-switcher` | **Date**: 2026-12-21

## Domain Extensions (`src/domain/models.rs`)

### `SyncSnapshot`
- Add `viewer_login: Option<String>` — Authenticated GitHub login returned by `viewer { login }`.

## Application State Extensions (`src/app/state.rs`)

### `ModalState::AccountAuth`
- `input: String` — In-memory masked token buffer (cleared as soon as modal closes).
- `is_onboarding: bool` — `true` when opened on startup with no token (`Esc` quits app); `false`
  when opened via `A` while authenticated (`Esc` cancels back to current account).
- `validating: bool` — `true` while `viewer { login }` validation is in flight.
- `dirty_warning: Option<usize>` — Count of Star Lists with unpushed staged orders when switching
  accounts (`None` if clean or onboarding).
- `error: Option<String>` — Inline validation or API error message (never contains the raw token).

### `AppState`
- Add `viewer_login: Option<String>` — Currently authenticated `@username`.

## New Actions & Effects (`src/app/action.rs`)

### `Action` Additions
- `OpenAccountModal` (`A` when no modal is open)
- `AccountAuthSucceeded { login: String }`
- `AccountAuthFailed(String)`

### `Effect` Additions
- `ValidateAndSwitchToken { token: String }` — Handled by `src/main.rs` to construct a candidate
  `GitHubClient`, call `fetch_viewer_login()`, swap the active `Option<GitHubClient>` on success,
  and emit `AccountAuthSucceeded { login }` or `AccountAuthFailed(err)`.

### Invariants
1. `AccountAuthSucceeded { login }` clears `lists`, `repos`, `rate_limit`, `staged_orders`,
   `selected_repo_ids`, `filter_query`, `filter_editing`, resets `selected_sidebar = 0` and
   `selected_repo = 0`, sets `viewer_login = Some(login)`, sets `modal = ModalState::None`, sets
   `sync_status = SyncStatus::Loading`, and returns `vec![Effect::FetchAll]`.
2. `ModalCancel` on `ModalState::AccountAuth { is_onboarding: true, .. }` sets `should_quit = true`.
3. `ModalCancel` on `ModalState::AccountAuth { is_onboarding: false, .. }` closes the modal and
   leaves all existing account state untouched.
4. `ModalConfirm` on `ModalState::AccountAuth` trims `input`, rejects empty input inline with zero
   effects, and is a no-op while `validating == true`.
5. `SyncSucceeded(snapshot)` updates `viewer_login` when `snapshot.viewer_login` is `Some`.

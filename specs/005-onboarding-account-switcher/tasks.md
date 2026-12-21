# Tasks: Onboarding & In-App GitHub Token / Account Switcher

**Input**: Design documents from `specs/005-onboarding-account-switcher/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `quickstart.md`

**Tests**: Deterministic unit tests for `AccountAuth` modal transitions, empty-token validation,
dirty-order warning, full account-switch state reset, and `viewer { login }` DTO deserialization
are required by Constitution Principle III and FR-008.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Maps to User Stories in `spec.md` (`[US1]`, `[US2]`, `[US3]`)
- Exact file paths included in every task

---

## Phase 1: Foundational — Viewer Login GraphQL & Domain/State Models

- [X] T001 [P] [US1] Add `SyncSnapshot.viewer_login` (`Option<String>`) per `specs/005-onboarding-account-switcher/data-model.md` in `src/domain/models.rs` (updating existing test fixtures)
- [X] T002 [P] [US1] Add `FETCH_VIEWER_LOGIN_QUERY` (`viewer { login }`), `ViewerLoginData` DTO + deserialization unit test, and add `login` to `FETCH_USER_LISTS_QUERY` / `ViewerListsDto` in `src/github/queries.rs`
- [X] T003 [US1] Add `GitHubClient::fetch_viewer_login(&self) -> Result<String, GitHubError>` and populate `SyncSnapshot.viewer_login` inside `fetch_all()` in `src/github/client.rs`

---

## Phase 2: Elm-Style State, Actions & Pure AccountAuth Transitions (US1, US2 & US3)

- [X] T004 [P] [US1] Add `AppState.viewer_login` (`Option<String>`) and `ModalState::AccountAuth` (`input`, `is_onboarding`, `validating`, `dirty_warning`, `error`) per `specs/005-onboarding-account-switcher/data-model.md` in `src/app/state.rs`
- [X] T005 [P] [US2] Add `Action::OpenAccountModal`, `Action::AccountAuthSucceeded { login }`, `Action::AccountAuthFailed(String)`, and `Effect::ValidateAndSwitchToken { token }` per `specs/005-onboarding-account-switcher/data-model.md` in `src/app/action.rs`
- [X] T006 [US1] Implement pure `update()` handlers for `OpenAccountModal` (populating `dirty_warning` when `has_dirty_orders()`), `ModalChar`/`ModalBackspace`/`ModalConfirm`/`ModalCancel` for `ModalState::AccountAuth` (onboarding `Esc` -> quit; switch `Esc` -> cancel; empty-token inline validation; ignore confirm while `validating`), `AccountAuthSucceeded` (clearing all previous in-memory state, setting `viewer_login`, emitting `Effect::FetchAll`), `AccountAuthFailed`, and updating `viewer_login` on `SyncSucceeded` in `src/app/update.rs`
- [X] T007 [US2] Add deterministic unit tests in `src/app/update.rs` covering onboarding `Esc` quit, empty-token validation, account switch `Esc` cancel, dirty-order warning detection, `AccountAuthSucceeded` full state reset + `Effect::FetchAll`, and `AccountAuthFailed` inline error preservation

---

## Phase 3: Masked AccountAuth Modal, `@username` Display & Runtime Wiring (US1, US2 & US3)

- [X] T008 [P] [US3] Display `@username` (when `state.viewer_login` is `Some`) in the bottom status bar in `src/ui/detail_pane.rs`
- [X] T009 [P] [US1] Render centered `ModalState::AccountAuth` with masked token input (`*`), brief PAT/`gh auth login` instructions, current `@username` (when switching), prominent dirty-order warning banner, validating indicator, and inline error message; also document `[A] Account / Switch Token` in `ModalState::Help` in `src/ui/modal.rs`
- [X] T010 [US1] Update `src/main.rs` to hold `Option<GitHubClient>` (opening `ModalState::AccountAuth { is_onboarding: true, .. }` on startup when `resolve_token()` fails instead of exiting), map `A` to `Action::OpenAccountModal`, route keys for `ModalState::AccountAuth`, and handle `Effect::ValidateAndSwitchToken` by validating via `fetch_viewer_login()` and swapping the in-memory `GitHubClient` on success without ever writing tokens to disk or logs

---

## Phase 4: Polish & Mandatory Quality Gates

- [X] T011 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete` and fix any formatting, pedantic lint, test, or unused-dependency issues across `Cargo.toml`, `src/`, and `tests/`

# Feature Specification: Onboarding & In-App GitHub Token / Account Switcher

**Feature Branch**: `005-onboarding-account-switcher`

**Created**: 2026-12-21

**Status**: Draft

**Input**: User description: "Feature 005: Onboarding & In-App GitHub Token / Account Switcher — On startup, if no GitHub token is available (no GITHUB_TOKEN / GH_TOKEN and gh auth token is unavailable), open an interactive Token/Onboarding modal instead of failing or exiting. The modal should mask token input, briefly explain what token is needed (e.g., GitHub PAT or gh auth login), validate the token against GitHub GraphQL (viewer { login }), and show a clear error if invalid without crashing. Inside the TUI, add a keybinding (A) to open the Account/Token modal at any time so a user with multiple GitHub accounts can switch tokens on the fly. Switching accounts must warn if there is an unpushed list order, then clear all in-memory state and fetch the new account's Star Lists and starred repos. Display the currently authenticated @username in the TUI header or status bar. Keep tokens in-memory only (never write tokens to disk or logs)."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Interactive Startup Onboarding Modal When No Token Is Found (Priority: P1)

As a first-time `gh-starry` user without `GITHUB_TOKEN`, `GH_TOKEN`, or an authenticated `gh` CLI
session, I want the application to launch cleanly into an interactive Token/Onboarding modal
instead of crashing or exiting with an error so that I can paste a GitHub Personal Access Token
(PAT) and start managing my Star Lists immediately.

**Why this priority**: Eliminates startup friction for users who do not have `gh` CLI installed or
env vars pre-configured.

**Independent Test**: Can be fully tested by launching `gh-starry` with no env tokens and no `gh`
CLI session, verifying the Onboarding modal opens with masked input and brief setup instructions,
submitting an invalid token to confirm an inline error appears without crashing, and submitting a
valid token to confirm `viewer { login }` validation succeeds and triggers a full sync.

**Acceptance Scenarios**:

1. **Given** neither `GITHUB_TOKEN` nor `GH_TOKEN` is set and `gh auth token` is unavailable,
   **When** the user launches `gh-starry`, **Then** the TUI starts cleanly and opens the
   Token/Onboarding modal explaining what token is needed (GitHub PAT with `read:user`/`user` scope
   or `gh auth login`) with a masked input field (`****...`).
2. **Given** the Token/Onboarding modal is open, **When** the user types or pastes a token and
   presses `Enter`, **Then** the application validates the token against GitHub GraphQL
   (`viewer { login }`) while showing a non-blocking validating indicator.
3. **Given** token validation fails (HTTP 401, GraphQL error, or network error), **When** the error
   returns, **Then** the modal stays open, displays a clear inline error message (never exposing the
   raw token), and lets the user edit or retry without crashing.
4. **Given** token validation succeeds, **When** the response returns `@login`, **Then** the modal
   closes, the authenticated `@login` appears in the TUI status/header bar, and `gh-starry`
   immediately fetches the account's Star Lists and starred repositories.
5. **Given** the user is on the startup Onboarding modal with no authenticated account yet,
   **When** the user presses `Esc` (or `Ctrl+C`), **Then** the application exits cleanly and
   restores the terminal.

---

### User Story 2 - On-the-Fly Account / Token Switcher (`A`) (Priority: P1)

As a developer with multiple GitHub accounts (e.g., personal and open-source/work accounts), I want
to press `A` at any time inside the TUI to open the Account/Token modal and switch to another
GitHub token on the fly so that I can organize Star Lists across accounts without restarting the
app.

**Why this priority**: Multi-account switching is a core productivity workflow for power users and
reuses the exact same masked validation modal as startup onboarding.

**Independent Test**: Can be fully tested in unit tests and live TUI by pressing `A` while
authenticated, confirming `Esc` cancels back to the current account without losing state, and
confirming a valid new token clears all prior in-memory state (`lists`, `repos`, `staged_orders`,
`selected_repo_ids`, `filter_query`, `rate_limit`), updates `@username`, and fetches the new
account's data.

**Acceptance Scenarios**:

1. **Given** the user is authenticated and no modal is open, **When** the user presses `A`,
   **Then** the Account/Token modal opens showing the current `@username` and a masked token input
   field.
2. **Given** the Account/Token modal is open while already authenticated, **When** the user presses
   `Esc`, **Then** the modal closes and the current account, client, and in-memory state remain
   completely untouched.
3. **Given** the user enters a valid token for a different GitHub account and presses `Enter`,
   **When** `viewer { login }` succeeds, **Then** all in-memory state from the previous account is
   cleared, the active GraphQL client is replaced in memory with the new token, `@username` updates
   to the new login, a success toast appears, and `Effect::FetchAll` fetches the new account's Star
   Lists and starred repositories.

---

### User Story 3 - Unpushed-Order Warning Before Account Switch & Active `@username` Display (Priority: P2)

As a user who may have unstaged/unpushed Star List reorders, I want `gh-starry` to warn me before
switching accounts if I have unpushed list orders, and I want to always see which `@username` is
currently authenticated in the TUI so that I never accidentally discard local reorders or mutate
the wrong account.

**Why this priority**: Prevents accidental loss of staged reorders and makes the active account
unmistakable (Constitution Principle IV).

**Independent Test**: Can be fully tested via unit tests by staging a reorder on a list, pressing
`A` to confirm a warning is shown (either inline in the Account modal or via a confirmation step),
and verifying `@username` renders in the Lists pane title or footer status bar.

**Acceptance Scenarios**:

1. **Given** one or more Star Lists have an unpushed local order (`has_dirty_orders() == true`),
   **When** the user presses `A`, **Then** the Account/Token modal prominently displays a warning
   that switching accounts will discard the `N` unpushed list order(s) (or prompts confirmation
   before switching).
2. **Given** the user is authenticated (via env var, `gh auth token`, or in-app modal), **When**
   the TUI renders, **Then** the currently authenticated `@username` is visibly displayed in the
   TUI header or status bar.
3. **Given** any token is entered or used in `gh-starry`, **When** the app runs or exits, **Then**
   the token lives strictly in memory and is NEVER written to disk, config files, or error logs.

---

### Edge Cases

- **Empty token submission**: Pressing `Enter` with an empty or whitespace-only token in the
  Account/Token modal is rejected inline (`"Token cannot be empty."`) with zero API calls.
- **Invalid token header characters**: Pasting a token with control characters or newlines is
  trimmed/rejected cleanly via `GitHubClient::new` without panicking.
- **Startup with env token or `gh auth token`**: Existing zero-config startup flow continues to
  work identically, additionally fetching `viewer { login }` as part of `fetch_all()` (or startup)
  so `@username` is displayed automatically without extra prompts.
- **Validation in flight**: Pressing `Enter` repeatedly while `viewer { login }` is already
  validating is ignored so duplicate validation requests do not race.
- **Help overlay**: Help overlay (`?`) documents the new `[A] Account / Switch Token` keybinding.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST NOT fail or exit on startup when `resolve_token()` returns
  `AuthError::MissingToken` (or `GhCliInvocation`); instead, it MUST enter the TUI cleanly and open
  `ModalState::AccountAuth` in onboarding mode (`is_onboarding: true`).
- **FR-002**: System MUST implement a lightweight GraphQL query `viewer { login }`
  (`FETCH_VIEWER_LOGIN_QUERY`) and `GitHubClient::fetch_viewer_login(&self) -> Result<String,
  GitHubError>`, and also include `viewer { login }` in `FETCH_USER_LISTS_QUERY` (or `SyncSnapshot`)
  so env/`gh`-authenticated sessions display `@username` automatically.
- **FR-003**: System MUST render `ModalState::AccountAuth` with masked token input (`*` per
  character, never echoing plaintext), brief setup instructions (GitHub PAT / `gh auth login`),
  inline validation/API error display, and a non-blocking validating indicator while checking the
  token.
- **FR-004**: System MUST bind `A` (when no modal is open and not filter-editing) to open
  `ModalState::AccountAuth` in account-switch mode (`is_onboarding: false`), showing the current
  `@username` and — if `state.has_dirty_orders()` — a prominent warning that switching accounts
  will discard unpushed list order(s).
- **FR-005**: Upon successful token validation (`Action::AccountAuthSucceeded { login, token }`),
  System MUST replace the active in-memory `GitHubClient`, clear all previous account state
  (`lists`, `repos`, `rate_limit`, `staged_orders`, `selected_repo_ids`, `filter_query`,
  `filter_editing`, selections), set `viewer_login = Some(login)`, close the modal, and emit
  `Effect::FetchAll`.
- **FR-006**: System MUST display the currently authenticated `@username` in the TUI (e.g., in the
  bottom status bar or Lists pane header) and document `[A] Switch Account` in the Help overlay (`?`).
- **FR-007**: Tokens MUST remain strictly in memory and MUST NEVER be written to disk, logs, or
  error messages (Constitution Principle II).
- **FR-008**: All Account/Token modal state transitions, empty-token validation, dirty-order
  warning detection, and account-switch state clearing MUST be pure functions in `src/app/update.rs`
  covered by deterministic unit tests requiring neither a terminal nor network access.
- **FR-009**: All code MUST satisfy all four mandatory quality gates (`cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) with zero
  `unwrap_used`/`expect_used` in non-test code and zero new dependencies.

### Key Entities

- **SyncSnapshot** (`src/domain/models.rs`): Add `viewer_login: Option<String>` so initial
  env/`gh`-authenticated sync populates `@username` with zero extra round-trips.
- **ModalState::AccountAuth** (`src/app/state.rs`):
  `{ input: String, is_onboarding: bool, validating: bool, dirty_warning: Option<usize>, error: Option<String> }`.
- **AppState** (`src/app/state.rs`): Add `viewer_login: Option<String>`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Launching `gh-starry` with no token opens the masked Onboarding modal instead of
  exiting with an error; entering a valid token validates via `viewer { login }` and loads the
  account's Star Lists and starred repos.
- **SC-002**: Pressing `A` at any time allows switching GitHub accounts on the fly, warning if
  unpushed list orders exist, clearing all previous in-memory state, and loading the new account.
- **SC-003**: `@username` is visibly displayed whenever authenticated, and no token is ever written
  to disk or echoed in plaintext.
- **SC-004**: 100% of Account/Token modal transitions, validation, and state-reset logic is covered
  by deterministic unit tests runnable without a terminal or network.
- **SC-005**: All four mandatory quality gates pass with zero warnings and zero unused dependencies.

## Assumptions

- `viewer { login }` is supported on GitHub GraphQL API v4 for all valid PATs (classic and
  fine-grained) and `gh auth token` tokens.
- Zero new external crates are required; token masking is rendered cleanly by `ratatui` using
  `"*".repeat(input.chars().count())`.

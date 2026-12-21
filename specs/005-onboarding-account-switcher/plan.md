# Implementation Plan: Onboarding & In-App GitHub Token / Account Switcher

**Branch**: `005-onboarding-account-switcher` | **Date**: 2026-12-21 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/005-onboarding-account-switcher/spec.md`

## Summary

Add interactive startup onboarding when no GitHub token is resolved and an on-the-fly Account/Token
switcher (`A`) inside `gh-starry`. Render a masked `AccountAuth` modal that validates tokens via
GitHub GraphQL `viewer { login }`, warns when unpushed list orders exist before switching accounts,
clears all in-memory state on switch, displays `@username` in the status bar, and keeps tokens
strictly in memory with zero disk persistence and zero new dependencies.

## Technical Context

**Language/Version**: Rust (Edition 2024, stable toolchain)

**Primary Dependencies**: Existing lean set (`ratatui`, `crossterm`, `tokio`, `reqwest` with
`rustls-tls`, `serde`, `serde_json`, `thiserror`, `anyhow`) — zero new crates added

**Storage**: None (tokens and account state live strictly in memory; never written to disk or logs)

**Testing**: `cargo nextest run` (pure unit tests for onboarding modal, account switch state reset,
dirty-order warning, empty-token validation, and `viewer { login }` DTO deserialization)

**Target Platform**: macOS & Linux terminal emulators (ANSI + UTF-8)

**Project Type**: Single standalone Rust binary (`gh-starry`)

**Constraints**: Zero `unwrap_used`/`expect_used` in non-test code; `clippy::pedantic` with
`-D warnings`; zero new dependencies; tokens never echoed in plaintext or written to disk

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Idiomatic, Panic-Free Rust**: PASS — Rust 2024 idioms, `clippy::pedantic`, zero
  `unwrap_used`/`expect_used` in non-test code.
- **II. Lean Footprint & Single Source of Truth**: PASS — zero new dependencies, tokens strictly in
  memory (never written to disk), pure TUI.
- **III. Elm-Style Testable Architecture (TEA)**: PASS — all `AccountAuth` modal transitions,
  validation, dirty-order warnings, and account-switch resets are pure functions in `src/app/update.rs`
  with deterministic unit tests.
- **IV. Safe, Transparent GitHub Mutations**: PASS — warns before switching accounts with unpushed
  list orders and displays `@username` so users always know which account is active.
- **V. Mandatory Quality Gates**: PASS — `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo nextest run`, `cargo machete`.

*Post-Design Re-Check*: All 5 principles remain satisfied with zero violations.

## Project Structure

### Source Code (repository root)

```text
src/
├── main.rs            # Optional startup GitHubClient, `A` keybinding, AccountAuth modal routing,
│                      # and ValidateAndSwitchToken async effect swapping in-memory client
├── domain/
│   └── models.rs      # Add `viewer_login: Option<String>` to `SyncSnapshot`
├── github/
│   ├── queries.rs     # Add `FETCH_VIEWER_LOGIN_QUERY` & `viewer.login` in `FETCH_USER_LISTS_QUERY`
│   └── client.rs      # Add `fetch_viewer_login()` & populate `SyncSnapshot.viewer_login`
├── app/
│   ├── state.rs       # Add `viewer_login: Option<String>` & `ModalState::AccountAuth`
│   ├── action.rs      # Add `OpenAccountModal`, `AccountAuthSucceeded`, `AccountAuthFailed`,
│   │                  # and `Effect::ValidateAndSwitchToken`
│   └── update.rs      # Pure AccountAuth modal transitions, dirty warning, full state reset + tests
└── ui/
    ├── detail_pane.rs # Display `@username` in status bar
    └── modal.rs       # Render masked `AccountAuth` modal & add `[A] Account` to `Help` overlay
```

## Complexity Tracking

No constitution violations; table not required.

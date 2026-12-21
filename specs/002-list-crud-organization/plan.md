# Implementation Plan: Star List CRUD and Multi-List Repo Organization

**Branch**: `002-list-crud-organization` | **Date**: 2026-12-20 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/002-list-crud-organization/spec.md`

## Summary

Extend `gh-starry` with full Star List CRUD (`createUserList`, `updateUserList`, `deleteUserList`)
and single/batch repository list membership management (`updateUserListsForItem`) inside the
existing Elm-style (TEA) TUI. Add `ModalState` overlays (`CreateList`, `RenameList`,
`ConfirmDeleteList`, `ManageLists` with tri-state batch checkboxes), multi-select (`Space`) in the
Repos pane, non-blocking sequential batch execution with fail-fast partial-progress reporting, and
transient toast notifications.

## Technical Context

**Language/Version**: Rust (Edition 2021, stable toolchain)

**Primary Dependencies**: Existing lean set (`ratatui`, `crossterm`, `tokio`, `reqwest` with
`rustls-tls`, `serde`, `serde_json`, `thiserror`, `anyhow`) — zero new crates added

**Storage**: None (GitHub.com is the single source of truth; immediate in-memory reconciliation from
mutation responses)

**Testing**: `cargo nextest run` (pure unit tests for modal transitions, tri-state batch planner,
reconciliation, and DTO deserialization)

**Target Platform**: macOS & Linux terminal emulators (ANSI + UTF-8)

**Project Type**: Single standalone Rust binary (`gh-starry`)

**Performance Goals**: Immediate in-memory UI updates on mutation completion (no 30–40s full
re-fetch); non-blocking async mutations

**Constraints**: Zero `unwrap_used`/`expect_used` in non-test code; `clippy::pedantic` with
`-D warnings`; zero new dependencies; strict preservation of untouched Star Lists during batch updates

**Scale/Scope**: Single-repo and multi-repo batch membership updates across arbitrary Star Lists

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Idiomatic, Panic-Free Rust**: PASS — all new code uses `thiserror`/`anyhow`, denies
  `unwrap_used`/`expect_used`, and passes `clippy::pedantic` with `-D warnings`.
- **II. Lean Footprint & Single Source of Truth**: PASS — zero new dependencies, no local SQLite,
  pure TUI modals only.
- **III. Elm-Style Testable Architecture (TEA)**: PASS — all modal state transitions, input
  validation, tri-state batch planning, and post-mutation reconciliation live in pure `src/app/`
  functions with deterministic unit tests.
- **IV. Safe, Transparent GitHub Mutations**: PASS — delete requires explicit confirmation modal;
  batch updates strictly preserve untouched `Indeterminate` lists per repo and halt immediately on
  mid-batch failure with accurate partial progress reporting.
- **V. Mandatory Quality Gates**: PASS — verified by `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete`.

*Post-Design Re-Check*: All 5 principles remain satisfied with zero violations.

## Project Structure

### Documentation (this feature)

```text
specs/002-list-crud-organization/
├── plan.md                        # This file
├── research.md                    # Phase 0 research decisions
├── data-model.md                  # ModalState, TriState, Toast, Actions, Effects
├── quickstart.md                  # End-to-end validation guide
├── contracts/
│   └── graphql-mutations.md       # createUserList, updateUserList, deleteUserList, updateUserListsForItem
├── checklists/
│   └── requirements.md            # Spec quality checklist
└── tasks.md                       # Phase 2 output (/speckit-tasks)
```

### Source Code (repository root)

```text
src/
├── main.rs            # Modal-aware key routing + async Effect dispatch for CRUD & batch updates
├── app/
│   ├── action.rs      # New CRUD, modal, multi-select, and batch completion Actions & Effects
│   ├── state.rs       # ModalState, TriState, ListCheckbox, Toast, selected_repo_ids, mutation_in_flight
│   └── update.rs      # Pure modal transitions, tri-state batch planner, reconciliation + unit tests
├── github/
│   ├── queries.rs     # CreateUserList, UpdateUserList, DeleteUserList mutations & serde DTOs
│   └── client.rs      # create_user_list, update_user_list, delete_user_list async methods
└── ui/
    ├── mod.rs         # Render active ModalState overlay on top of 2-pane layout
    ├── modal.rs       # Centered modals: CreateList, RenameList, ConfirmDeleteList, ManageLists
    ├── repos_pane.rs  # Multi-select visual markers ([x]/[ ]) and selected count in title
    ├── detail_pane.rs # Toast notification rendering + updated keybinding hints
    └── theme.rs       # Modal, toast (info/success/error), and multi-select styles
```

**Structure Decision**: Extends Feature 001's exact module boundaries, adding only `src/ui/modal.rs`
(matching `IDEA.md`'s planned layout).

## Complexity Tracking

No constitution violations; table not required.

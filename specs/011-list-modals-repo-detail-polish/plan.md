# Implementation Plan: Unified Star List Create/Edit & Details Modals and Compact Resizable Repo Detail Modal

**Branch**: `feat/list-modals-and-repo-detail-polish` | **Date**: 2026-12-21 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `specs/011-list-modals-repo-detail-polish/spec.md`

## Summary

Unify Star List creation and editing into a single DRY `ModalState::ListForm` (Name, Description, Private/Public) backed by an extended `createUserList` GraphQL mutation; add a focus-aware `ModalState::ListDetail` modal (`i`/`Enter` on Lists pane, including a concise summary for "All Starred"); and polish `ModalState::RepoDetail` with a compact ~58% width + content-fit height default, interactive `[`/`]`/`-`/`+`/`0` keyboard resizing clamped to terminal bounds, and removal of topics.

## Technical Context

**Language/Version**: Rust (Edition 2024, MSRV per `Cargo.toml`)
**Primary Dependencies**: `ratatui`, `crossterm`, `tokio`, `reqwest`, `serde`, `serde_json`, `thiserror`, `anyhow` (zero new crates)
**Storage**: None (GitHub.com is single source of truth)
**Testing**: `cargo nextest run` (unit tests + `ratatui::backend::TestBackend` rendering tests)
**Target Platform**: Cross-platform terminal TUI (macOS / Linux / Windows)
**Project Type**: Single-binary Rust TUI (`gh-starry`)
**Performance Goals**: Zero unnecessary allocations/clones in `view()`; instant, panic-free differential rendering
**Constraints**: Elm-style TEA (`State -> Action -> pure update() -> view()`); `clippy::pedantic` + `unwrap_used`/`expect_used` denied in non-test code

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Idiomatic, Panic-Free Rust**: PASS — All geometry clamping uses `saturating_sub` / `clamp` / `min` / `max`; zero `unwrap()`/`expect()` in production code.
- **II. Lean Footprint & Single Source of Truth**: PASS — Zero new crates; no local storage; `createUserList` sends all fields directly to GitHub.
- **III. Elm-Style Testable Architecture (TEA)**: PASS — All modal state, field navigation, resize clamping, and focus-aware routing live in pure `update()`/`modal_update.rs` and pure `view()` helpers, 100% unit-testable without TTY or network.
- **IV. Safe, Transparent GitHub Mutations**: PASS — `createUserList` is a single explicit user-confirmed mutation; validation prevents empty-name requests.
- **V. Mandatory Quality Gates**: PASS — `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete` will be run at verification.

## Project Structure

### Documentation (this feature)

```text
specs/011-list-modals-repo-detail-polish/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
└── tasks.md
```

### Source Code (repository root)

```text
src/
├── main.rs               # Focus-aware i/Enter dispatch, ListForm & RepoDetail resize keybindings, CreateList effect wiring
├── app/
│   ├── mod.rs            # Export ListFormField, ListFormMode
│   ├── state.rs          # Unified ModalState::ListForm, ModalState::ListDetail, RepoDetail geometry fields
│   ├── action.rs         # OpenListDetail, ListForm* actions, RepoDetail resize actions, extended Effect::CreateList
│   ├── update.rs         # Route OpenListDetail, ListForm*, RepoDetail resize actions
│   └── modal_update.rs   # Unified ListForm input/validation/submit, ListDetail scroll, RepoDetail resize clamping
├── github/
│   ├── queries.rs        # Extend CREATE_USER_LIST_MUTATION with description & isPrivate
│   └── client.rs         # Extend GitHubClient::create_user_list(name, description, is_private)
└── ui/
    └── modal.rs          # Unified render_list_form_modal, render_list_detail, compact resizable render_repo_detail (no topics), updated help modal
```

## Complexity Tracking

No constitution violations or new dependencies.

# Implementation Plan: TUI Export, Fuzzy Filter, and Polish

**Branch**: `004-export-filter-polish` | **Date**: 2026-12-20 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/004-export-filter-polish/spec.md`

## Summary

Complete Phase 4 of `gh-starry` with zero new external dependencies: fetch repository topics in
GraphQL, add a pure fuzzy filter (`src/domain/filter.rs`, activated by `/`), add pure Markdown
(awesome-list) and JSON exporters (`src/export/mod.rs`) wired to an in-TUI Export modal (`e`), add
non-blocking open-in-browser (`o`) using OS-native `open`/`xdg-open`, and add a centered Help
overlay (`?`).

## Technical Context

**Language/Version**: Rust (Edition 2024, stable toolchain)

**Primary Dependencies**: Existing lean set (`ratatui`, `crossterm`, `tokio`, `reqwest`, `serde`,
`serde_json`, `thiserror`, `anyhow`) — zero new crates added

**Storage**: None (GitHub.com is the single source of truth; user-initiated export writes only the
explicitly requested Markdown/JSON file)

**Testing**: `cargo nextest run` (pure unit tests for fuzzy filter, Markdown/JSON export, modal
transitions, and GraphQL topic deserialization)

**Target Platform**: macOS & Linux terminal emulators (ANSI + UTF-8)

**Project Type**: Single standalone Rust binary (`gh-starry`)

**Performance Goals**: Instant live filtering on every keystroke; non-blocking file export & browser
launch

**Constraints**: Zero `unwrap_used`/`expect_used` in non-test code; `clippy::pedantic` with
`-D warnings`; zero new dependencies; pure TUI (no CLI export flags)

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Idiomatic, Panic-Free Rust**: PASS — Rust 2024 idioms, `clippy::pedantic`, zero
  `unwrap_used`/`expect_used` in non-test code.
- **II. Lean Footprint & Single Source of Truth**: PASS — zero new dependencies, no SQLite, pure TUI
  (no CLI export flags).
- **III. Elm-Style Testable Architecture (TEA)**: PASS — `src/domain/filter.rs`, `src/export/mod.rs`,
  and `src/app/update.rs` are 100% pure and unit-tested without TTY or network.
- **IV. Safe, Transparent GitHub Mutations**: PASS — Feature 004 adds no remote mutations and guards
  manual `J`/`K` reordering while a filter is active.
- **V. Mandatory Quality Gates**: PASS — `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo nextest run`, `cargo machete`.

*Post-Design Re-Check*: All 5 principles remain satisfied with zero violations.

## Project Structure

### Source Code (repository root)

```text
src/
├── lib.rs             # Export new `export` module
├── main.rs            # Wire `/`, `e`, `o`, `?` keybindings + ExportToFile & OpenInBrowser effects
├── domain/
│   ├── mod.rs         # Export `filter` module
│   ├── models.rs      # Add `topics: Vec<String>` to `Repository`
│   └── filter.rs      # Pure case-insensitive multi-token + subsequence fuzzy matcher + unit tests
├── export/
│   └── mod.rs         # Pure Markdown (awesome-list) & JSON exporters + default filename helper + tests
├── github/
│   ├── queries.rs     # Add `repositoryTopics(first: 10)` to `FETCH_STARRED_REPOS_QUERY` & DTOs
│   └── client.rs      # Map `repositoryTopics` into `Repository.topics`
├── app/
│   ├── state.rs       # Add `filter_query`, `filter_editing`, `ModalState::Export`, `ModalState::Help`
│   ├── action.rs      # Add Filter, Export, Browser, and Help Actions & Effects
│   └── update.rs      # Pure handlers for filter, export modal, browser, help + unit tests
└── ui/
    ├── repos_pane.rs  # Render active `/query` indicator in Repos pane title
    ├── detail_pane.rs # Display repo topics + updated key hints (`[/] Filter [e] Export [o] Open [?]`)
    └── modal.rs       # Render `Export` modal and `Help` overlay
```

## Complexity Tracking

No constitution violations; table not required.

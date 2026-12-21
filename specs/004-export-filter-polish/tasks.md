# Tasks: TUI Export, Fuzzy Filter, and Polish

**Input**: Design documents from `specs/004-export-filter-polish/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `quickstart.md`

**Tests**: Deterministic unit tests for fuzzy filtering, Markdown/JSON export serialization,
GraphQL topic parsing, and Elm-style state transitions are required by Constitution Principle III.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Maps to User Stories in `spec.md` (`[US1]`, `[US2]`, `[US3]`)
- Exact file paths included in every task

---

## Phase 1: Foundational — Repository Topics, Pure Fuzzy Filter & Pure Exporters

- [ ] T001 [P] [US2] Add `Repository.topics` (`Vec<String>`) per `specs/004-export-filter-polish/data-model.md` in `src/domain/models.rs`, update `FETCH_STARRED_REPOS_QUERY` and DTOs with `repositoryTopics(first: 10)` in `src/github/queries.rs`, and map topics in `src/github/client.rs` (updating existing test fixtures)
- [ ] T002 [P] [US2] Implement pure multi-token + subsequence fuzzy matcher `matches_filter(repo: &Repository, query: &str) -> bool` across `name_with_owner`, `description`, `topics`, and `primary_language`, plus unit tests, in `src/domain/filter.rs` (exported in `src/domain/mod.rs`)
- [ ] T003 [P] [US1] Implement `ExportFormat`, `ExportScope`, `ExportRepo`, `ExportSection`, `default_export_path()`, `export_markdown()` (awesome-list format), and `export_json()` (pretty-printed JSON) per `specs/004-export-filter-polish/data-model.md`, plus unit tests, in `src/export/mod.rs` (exported in `src/lib.rs`)

---

## Phase 2: Application State, Actions & Pure Transitions (US1, US2 & US3)

- [ ] T004 [P] Add `AppState.filter_query`, `AppState.filter_editing`, `ModalState::Export`, and `ModalState::Help` per `specs/004-export-filter-polish/data-model.md`, and apply `matches_filter` inside `AppState::visible_repos()`, in `src/app/state.rs`
- [ ] T005 [P] Add Filter, Export, Browser, and Help `Action` and `Effect` variants (`Effect::ExportToFile`, `Effect::OpenInBrowser`) per `specs/004-export-filter-polish/data-model.md` in `src/app/action.rs`
- [ ] T006 [US2] Implement pure `update()` handlers for `StartFilter`, `FilterChar`, `FilterBackspace`, `FilterConfirm`, `ClearFilter`, clearing filter on sidebar switch, and blocking manual `J`/`K` reorder while filter is active in `src/app/update.rs`
- [ ] T007 [US1] Implement pure `update()` handlers for `OpenExportModal`, `ExportToggleScope`, `ExportToggleFormat`, `ModalChar`/`ModalBackspace`/`ModalConfirm` for `ModalState::Export` (inline empty-path validation + building `ExportSection`s for `CurrentView` or `AllLists` + emitting `Effect::ExportToFile`), and `ExportCompleted` in `src/app/update.rs`
- [ ] T008 [US3] Implement pure `update()` handlers for `OpenSelectedInBrowser`, `BrowserOpenCompleted`, and `ToggleHelp` in `src/app/update.rs`
- [ ] T009 [US2] Add unit tests in `src/app/update.rs` covering live filter + `J`/`K` guard, Export modal validation & effect emission, `OpenSelectedInBrowser`, and `ToggleHelp`

---

## Phase 3: TUI Rendering & Event Loop Integration (US1, US2 & US3)

- [ ] T010 [P] [US2] Display active `/filter_query` indicator in the Repos pane title in `src/ui/repos_pane.rs`
- [ ] T011 [P] [US3] Display repository topics (when present) and updated footer keybinding hints (`[/] Filter [e] Export [o] Open [?] Help`) in `src/ui/detail_pane.rs`
- [ ] T012 [P] [US1] Render centered `ModalState::Export` (scope, format, editable path, validation error) and `ModalState::Help` (categorized keybindings) in `src/ui/modal.rs`
- [ ] T013 [US3] Wire `/`, `e`, `o`, `?`, `filter_editing` key routing, `Export` & `Help` modal routing, and async dispatch for `Effect::ExportToFile` (`tokio::fs` or `std::fs::write` via `spawn_blocking`) and `Effect::OpenInBrowser` (`open` on macOS / `xdg-open` on Linux with `Stdio::null()`) in `src/main.rs`

---

## Phase 4: Polish & Mandatory Quality Gates

- [ ] T014 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete` and fix any formatting, pedantic lint, test, or unused-dependency issues across `Cargo.toml`, `src/`, and `tests/`

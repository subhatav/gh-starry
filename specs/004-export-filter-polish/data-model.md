# Data Model: TUI Export, Fuzzy Filter, and Polish

**Feature**: `004-export-filter-polish` | **Date**: 2026-12-20

## Domain Extensions

### `Repository` (`src/domain/models.rs`)
- Add `topics: Vec<String>` — Repository topic names fetched from `repositoryTopics(first: 10)`.

### Export Types (`src/export/mod.rs`)
- `ExportFormat`: `Markdown` | `Json`
- `ExportScope`: `CurrentView` | `AllLists`
- `ExportRepo`: `{ name_with_owner, url, description, stargazer_count, primary_language, topics }`
- `ExportSection`: `{ title: String, description: Option<String>, repos: Vec<ExportRepo> }`

## Application State Extensions (`src/app/state.rs`)

### `ModalState` Additions
- `Export { scope: ExportScope, format: ExportFormat, path: String, validation_error: Option<String> }`
- `Help`

### `AppState` Additions
- `filter_query: String` — Active fuzzy filter query (empty = unfiltered).
- `filter_editing: bool` — True while `/` filter input bar is capturing keystrokes.

## New Actions & Effects (`src/app/action.rs`)

### `Action` Additions
- `StartFilter` (`/`)
- `FilterChar(char)` / `FilterBackspace`
- `FilterConfirm` (`Enter` while `filter_editing`)
- `ClearFilter` (`Esc`)
- `OpenExportModal` (`e`)
- `ExportToggleScope` (`Tab` / `Left` / `Right` in Export modal)
- `ExportToggleFormat` (`Ctrl+F` or `Up`/`Down` in Export modal)
- `ExportCompleted(Result<String, String>)`
- `OpenSelectedInBrowser` (`o`)
- `BrowserOpenCompleted(Result<String, String>)`
- `ToggleHelp` (`?`)

### `Effect` Additions
- `ExportToFile { path: String, content: String }`
- `OpenInBrowser { url: String }`

### Invariants
1. `visible_repos()` applies `matches_filter(repo, &self.filter_query)` whenever
   `!self.filter_query.is_empty()`.
2. Switching sidebar entries clears `filter_query` and sets `filter_editing = false`.
3. Manual reorder (`J`/`K`) is blocked with an info toast when `!self.filter_query.is_empty()`.
4. `Export` modal trims `path` and rejects empty paths inline with zero file writes.

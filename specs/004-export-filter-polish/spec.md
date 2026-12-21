# Feature Specification: TUI Export, Fuzzy Filter, and Polish

**Feature Branch**: `004-export-filter-polish`

**Created**: 2026-12-20

**Status**: Draft

**Input**: User description: "Feature 004: TUI Export, Fuzzy Filter, and Polish — Export modal inside the TUI (e) to export current list or all lists to Markdown (awesome-list format) or JSON, Fuzzy filter (/) across repo name, description, topics, and language, Open selected repo in default browser (o) and Help overlay (?)."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Export Star Lists to Markdown or JSON Inside the TUI (Priority: P1)

As a GitHub user curating Star Lists, I want to press `e` inside `gh-starry` to open an Export
modal where I can choose scope (Current List or All Lists), format (Markdown awesome-list or JSON),
and output file path so that I can share or back up my curated lists without CLI flags or external
scripts.

**Why this priority**: In-TUI export completes the core curation workflow while respecting
Constitution Principle II (pure TUI with zero CLI export flags).

**Independent Test**: Can be fully tested via pure unit tests for Markdown (awesome-list format)
and JSON serializers in `src/export/mod.rs` (including empty lists, missing descriptions, special
characters, and current-list vs all-lists scopes) plus modal state tests in `src/app/update.rs`.

**Acceptance Scenarios**:

1. **Given** `gh-starry` is running, **When** the user presses `e`, **Then** an Export modal opens
   allowing selection of scope (`Current View` vs `All Lists`), format (`Markdown` vs `JSON`), and
   an editable output file path with a sensible default filename (e.g., `<slug>.md` or
   `gh-starry-lists.json`).
2. **Given** the Export modal is open, **When** the user confirms with `Enter`, **Then** the
   application writes valid Markdown (awesome-list style: `# <List Name>`, `- [owner/repo](url) —
   description (stars, language)`) or pretty-printed JSON to the chosen path and displays a success
   toast with the written path.
3. **Given** the output path cannot be written (e.g., invalid directory or permission error),
   **When** export executes, **Then** an error toast reports the failure reason without panicking.

---

### User Story 2 - Live Fuzzy Filter Across Repositories (Priority: P1)

As a GitHub user with hundreds of starred repositories, I want to press `/` to type a live filter
query that matches across repository name, description, topics, and primary language so that I can
locate any repository in milliseconds.

**Why this priority**: Fast keyboard-first discovery is essential when navigating large star
collections.

**Independent Test**: Can be fully verified in unit tests by fetching repository topics in GraphQL
DTOs, applying fuzzy/case-insensitive matching across `name_with_owner`, `description`, `topics`,
and `primary_language`, and verifying selection clamping and `Esc` filter clearing.

**Acceptance Scenarios**:

1. **Given** the user is browsing any view (`All Stars`, `Uncategorized`, or a Star List),
   **When** the user presses `/`, **Then** filter input mode activates in the Repos pane header or
   footer and every keystroke immediately filters the visible repositories across name, description,
   topics, and primary language.
2. **Given** filter input mode is active, **When** the user presses `Enter`, **Then** input mode
   closes while keeping the active filter applied so the user can navigate (`j`/`k`), multi-select
   (`Space`), or open (`o`) filtered repositories.
3. **Given** a filter is active (in or out of input mode), **When** the user presses `Esc`,
   **Then** the filter query clears and all repositories in the active view reappear.

---

### User Story 3 - Open Repository in Default Browser & Help Overlay (Priority: P2)

As a keyboard-first developer, I want to press `o` to open the currently selected repository's URL
in my system default browser and press `?` to toggle a discoverable Help overlay listing all
keybindings so that `gh-starry` feels complete and self-documenting.

**Why this priority**: Completes daily usability and makes every keybinding across Features 001–004
instantly discoverable.

**Independent Test**: Can be tested via unit tests for `OpenInBrowser` effect emission, `Help`
modal toggling (`?` / `Esc` / `q`), and live verification of `open` (macOS) / `xdg-open` (Linux).

**Acceptance Scenarios**:

1. **Given** a repository is selected, **When** the user presses `o`, **Then** the application
   launches the system default browser (`open` on macOS, `xdg-open` on Linux) for `repo.url`
   without blocking or corrupting the TUI, and displays a brief info toast (or error toast if launch
   fails).
2. **Given** no modal is open, **When** the user presses `?`, **Then** a centered Help overlay
   displays all keybindings grouped by category (Navigation, Organization, Sorting & Push, Export &
   Utilities); pressing `?`, `Esc`, or `q` closes the overlay.

---

### Edge Cases

- **No repository selected on `o`**: Pressing `o` on an empty view is a safe no-op with zero errors.
- **Empty export path**: Submitting an empty or whitespace-only file path in the Export modal is
  rejected inline with a validation error and writes nothing to disk.
- **Repository with no topics**: `repositoryTopics` returning empty nodes is handled cleanly as
  `Vec::new()` without panicking; fuzzy matching still checks name, description, and language.
- **Manual reorder (`J`/`K`) while a filter is active**: Blocked with an info toast (`"Clear filter
  (Esc) before manually reordering."`) so filtered indices never corrupt the full list order.
- **Switching sidebar entries while filter is active**: Clears the active filter cleanly and resets
  selection to `0`.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST fetch repository topics (`repositoryTopics(first: 10) { nodes { topic {
  name } } }`) in `FETCH_STARRED_REPOS_QUERY` and store `topics: Vec<String>` on `Repository`.
- **FR-002**: System MUST implement pure Markdown (awesome-list format) and pretty-printed JSON
  exporters in `src/export/mod.rs` supporting both `CurrentView` and `AllLists` scopes, covered by
  deterministic unit tests.
- **FR-003**: System MUST provide an in-TUI Export modal (`e`) allowing selection of scope, format,
  and editable output file path with inline empty-path validation, writing the file asynchronously
  and reporting success or error via `Toast`.
- **FR-004**: System MUST implement pure fuzzy/subsequence + case-insensitive substring matching
  across `name_with_owner`, `description`, `topics`, and `primary_language`, activated via `/` with
  live filtering, `Enter` to lock filter for navigation, and `Esc` to clear.
- **FR-005**: System MUST block manual `J`/`K` reordering while a filter is active and inform the
  user via `Toast`.
- **FR-006**: System MUST open the selected repository's `url` in the system default browser (`o`)
  using OS-native non-blocking command dispatch (`open` on macOS, `xdg-open` on Linux) with zero
  new external crates.
- **FR-007**: System MUST provide a toggleable centered Help overlay (`?`) documenting all
  keybindings across Navigation, List CRUD, Multi-Select/Manage Lists, Sorting/Push, Filter, and
  Export.
- **FR-008**: All code MUST satisfy all four mandatory quality gates (`cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`) with zero
  `unwrap_used`/`expect_used` in non-test code and zero new dependencies.

### Key Entities

- **ExportFormat**: `Markdown`, `Json`.
- **ExportScope**: `CurrentView`, `AllLists`.
- **ModalState Extensions**: `Export { scope: ExportScope, format: ExportFormat, path: String, validation_error: Option<String> }`, `Help`.
- **AppState Extensions**: `filter_query: String`, `filter_editing: bool`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Users can export the current view or all Star Lists to valid Markdown (awesome-list)
  or JSON directly from the TUI (`e`) with zero CLI flags.
- **SC-002**: Typing a filter query (`/`) filters repositories live across name, description,
  topics, and primary language, and `Esc` cleanly restores the unfiltered view.
- **SC-003**: Pressing `o` opens the selected repository in the default browser without disrupting
  the TUI, and pressing `?` toggles a complete Help overlay.
- **SC-004**: 100% of export serialization, fuzzy matching, and modal state transitions are covered
  by deterministic unit tests runnable without a terminal or network.
- **SC-005**: All four mandatory quality gates pass with zero warnings and zero unused dependencies.

## Assumptions

- Using OS-native `open` (macOS) / `xdg-open` (Linux) via `std::process::Command` keeps `Cargo.toml`
  completely lean with zero new crates (Constitution Principle II).
- Feature 004 completes the 4-phase roadmap defined in `IDEA.md`.

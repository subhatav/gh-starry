# Research: TUI Export, Fuzzy Filter, and Polish

**Feature**: `004-export-filter-polish` | **Date**: 2026-12-20

## 1. Zero-Dependency Fuzzy Matching

- **Decision**: Implement a pure, case-insensitive multi-token + subsequence fuzzy matcher in
  `src/domain/filter.rs` matching against `name_with_owner`, `description`, `topics`, and
  `primary_language`. Every whitespace-separated token in the query must match (either as a
  case-insensitive substring or ordered character subsequence) across the combined searchable fields.
- **Rationale**: Zero external crates (Constitution Principle II), O(N) over typical star counts,
  100% deterministic, and trivially unit-testable.
- **Alternatives considered**:
  - `nucleo` / `fuzzy-matcher`: Extra crate dependency not needed for repository metadata filtering.

## 2. In-TUI Markdown (Awesome-List) & JSON Export

- **Decision**: Implement pure serializers `export_markdown(&[ExportSection]) -> String` and
  `export_json(&[ExportSection]) -> Result<String, serde_json::Error>` in `src/export/mod.rs` using
  existing `serde` + `serde_json`. Write files via `std::fs::write` inside an async `Effect::ExportToFile`
  handler so the TUI never blocks and surfaces I/O errors cleanly via `Toast`.
- **Rationale**: Pure formatting functions are 100% unit-testable; `serde_json::to_string_pretty` is
  already in `Cargo.toml`.

## 3. Open in Default Browser Without Extra Crates

- **Decision**: Spawn OS-native browser launcher (`open` on macOS via `cfg(target_os = "macos")`,
  `xdg-open` on Linux) with `Stdio::null()` for stdout/stderr so child output never corrupts the
  ratatui alternate screen.
- **Rationale**: Zero new dependencies (Constitution Principle II) and clean terminal preservation.

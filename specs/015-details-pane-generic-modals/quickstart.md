# Quickstart & Validation Guide: Repo Details Pane Resizing, Restored Modal Topics, and Generic Modal Behavior

**Feature**: `015-details-pane-generic-modals`

## Automated Quality Gates (Mandatory)

Run all four gates from the repository root:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo machete
```

## Key Verification Scenarios

1. **Bottom Repo Details Pane Content & Resizing**:
   - Launch `gh-starry` (or run `detail_pane` rendering tests) with a repository that has Star Lists, topics, and a multi-line description.
   - Verify the bottom pane shows `Lists:` and the wrapped description, and omits stars, language, updated date, URL, and topics.
   - Press `}` repeatedly to grow the bottom pane and verify more wrapped description lines appear while the repos table shrinks safely.
   - Press `{` repeatedly to shrink down to `MIN_DETAIL_PANE_HEIGHT` without layout corruption.
   - Press `|` to reset both sidebar width and bottom Repo Details Pane height back to their defaults.

2. **Repo Details Modal Topics & Simplified Sizing**:
   - Highlight a repository with topics and press `Enter` or `i`.
   - Verify all metadata appears, including `Topics:` badges.
   - Highlight a repository with no topics and press `Enter` or `i`; verify no empty `Topics:` line appears.
   - Verify `j`/`k` scrolls long content, `Esc`/`q`/`Enter`/`i` closes the modal, and no modal resize hints (`[/], -/+, 0`) appear.

3. **Generic Modal Consistency & Help Modal**:
   - Open Help (`?`) and verify `{ / }` (resize details pane) and `|` (`Reset layout`, clearly distinct from `z` `Reset order`) are documented, and old modal resize bindings are removed.
   - Verify standard modals (`RepoDetail`, `ListDetail`, `Help`, confirmations) render centered and clamped cleanly on small terminal sizes (down to `40x12` in unit tests).

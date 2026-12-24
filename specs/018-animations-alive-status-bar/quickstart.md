# Quickstart & Validation Guide: Feature 018

## Automated Quality Gates

Run all four mandatory constitution gates from the repository root:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo machete
```

## Key Validation Scenarios

1. **Alive Top Status Bar**:
   - Launch `gh-starry` and observe the crisp `* gh-starry` brand motif, the live state pill during actions/sync/push, and the calm breathing `● Ready` indicator when idle.
   - Trigger sync (`r`), filter (`/`), sort (`s`), theme switch (`t`), and list reorder (`J`/`K`) — verify the live pill reflects active states and pulses smoothly, then settles back to 200ms idle cadence.
   - Resize terminal down to 60–80 columns — verify zero clipping or panics.
2. **Non-Blocking Modals**:
   - Open any modal (`?`, `s`, `t`, `n`, `p`, `l`, `e`, or quit confirmation) while syncing or idle — verify the top status bar shimmer/wave and any active spinners continue advancing without freezing.
3. **Unified Modal Chrome & Footers**:
   - Open every modal variant across all 4 themes (GitHub Dark, GitHub Light, Gruvbox Dark, Gruvbox Light) — verify consistent borders, `─` top footer divider, bracketed keycaps (`[Enter]`, `[Esc]`), semantic key-hint colors, and clean wrapping on narrow terminals.
4. **Quit Confirmation & Panic Exit**:
   - With no staged changes and no active sync/push: press `q` → exits immediately.
   - With staged reorder changes or active sync/push: press `q` → opens standardized `ConfirmQuit` modal.
   - Press `Esc` or `n` → cancels cleanly without losing staged changes.
   - Press `q` a second time while `ConfirmQuit` is open (or `Ctrl+C` at any time) → exits immediately with clean terminal restoration.

# Quickstart Validation: Onboarding & In-App GitHub Token / Account Switcher

**Feature**: `005-onboarding-account-switcher` | **Date**: 2026-12-21

## 1. Run Mandatory Quality Gates (Offline, No Terminal Required)

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo nextest run
cargo machete
```

**Expected**: All four commands exit `0` with zero warnings and zero unused dependencies.

## 2. End-to-End TUI Verification

1. **Startup Onboarding (No Token)**:
   - Run with `GITHUB_TOKEN="" GH_TOKEN="" PATH="/usr/bin:/bin" ./target/debug/gh-starry` (so `gh`
     is not found).
   - Verify TUI launches cleanly into the Onboarding modal with masked input (`****`), enter an
     invalid token -> verify inline error without crashing; enter a valid PAT -> verify `@username`
     appears and Star Lists load.
2. **Account Switcher (`A`)**:
   - Press `A` while authenticated -> verify current `@username` is shown; press `Esc` -> cancels
     cleanly.
   - Stage a reorder on a list (`S`), press `A` -> verify red warning banner about discarding
     unpushed list order(s).
   - Submit a second account's token -> verify previous state clears, `@username` updates, and new
     account's Star Lists load.

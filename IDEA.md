# gh-starry — Project Idea

> A fast, lean, keyboard-first Rust TUI for organizing and reordering GitHub Star Lists directly on GitHub.com.
> *(Bonus: the `gh-starry` binary name is also naturally compatible with `gh` CLI extensions: `gh starry`.)*

---

## 1. Vision & Core Goals

1. **GitHub.com as Single Source of Truth** — no local database to drift out of sync; fetch live state from GitHub and push changes directly back to GitHub.com.
2. **Fetch all GitHub Star Lists** (plus All Stars / Uncategorized view) for your GitHub account.
3. **Organize repos across single or multiple lists** — fast multi-select, fuzzy search, and instant list membership updates.
4. **Sort & Reorder repos inside lists ON GitHub.com (First-Class Feature)** — sort by attribute or manually reorder in the TUI, then push the exact new order back to GitHub.com with minimal API calls.
5. **Export** — export any list (or all lists) to Markdown (awesome-list format) or JSON.
6. **High performance, lean footprint, best code quality** — zero unnecessary dependencies (no SQLite), strict `clippy::pedantic`, panic-free Rust, Elm-style testable architecture.

---

## 2. How Reordering Works on GitHub.com (Critical Design)

### The GitHub GraphQL Constraint
- GitHub's **REST API** does not support User Star Lists; only **GraphQL API v4** does (`viewer.lists`, `updateUserListsForItem`, `createUserList`, `updateUserList`, `deleteUserList`).
- GitHub's GraphQL API does **not** expose a `position` field for list items. Instead, GitHub.com displays a Star List's items in **reverse chronological order of when each item was added to that list** (LIFO — most recently added item appears at the top).

### How `gh-starry` Updates Order on GitHub.com
To set a list `L` to target order `[A, B, C, ...]` (where `A` is at the top on GitHub.com):
1. **Stage changes in memory**: You sort (by stars, updated, name, language) or manually reorder (`J`/`K`) freely in the TUI with zero API calls until you're happy.
2. **Compute Minimal Diff**:
   - Because GitHub only lets us "move an item to the top" (by removing `L` and re-adding `L`), any suffix of the target order that is already a subsequence of the current GitHub order does **not** need to be touched.
   - Only the minimal set of items that must move above that suffix are queued for mutation.
3. **Preview & Confirm (`P` to Push)**:
   - TUI shows exact mutation count (e.g., *"Push new order for [Rust TUI]? 6 repos to move = 12 API calls. Rate limit remaining: 4,980"*).
4. **Safe Sequential Execution**:
   - For each repo to move (processed in **reverse target order** so the desired top item is added last):
     1. Call `updateUserListsForItem` with `[all_other_lists_for_this_repo]` (removes `L`, **strictly preserving all other lists** the repo belongs to).
     2. Call `updateUserListsForItem` with `[all_other_lists_for_this_repo, L]` (re-adds `L` with a newer timestamp).
   - Sequential await with a small configurable pacing delay (respecting GitHub's timestamp granularity & secondary rate limits) and a live progress bar in the TUI.
   - **Crash/Error Safety**: If a mutation fails mid-push, stop immediately, report which repos were updated, and re-fetch the list so TUI state never lies.

### Phase 1 Verification Spike (Before Full UI)
Before building the full reorder UI, we will run a tiny verification against a real test Star List to confirm:
- Exact display order on GitHub.com (LIFO vs FIFO).
- Minimum delay required between sequential `updateUserListsForItem` calls for deterministic ordering (e.g., 100ms vs 1s timestamp resolution).

---

## 3. Tech Stack (Lean & Zero-Bloat)

| Layer | Crate | Why |
|---|---|---|
| **TUI Rendering** | `ratatui` + `crossterm` | De facto Rust TUI standard; tiny footprint, fast differential rendering. |
| **Async Runtime** | `tokio` (minimal features) | Non-blocking GraphQL I/O while UI stays responsive at 60fps. |
| **HTTP / GraphQL** | `reqwest` (`rustls-tls`, `json`) | Pure-Rust TLS (no OpenSSL), auto-respects `HTTP_PROXY`/`HTTPS_PROXY`. |
| **Serialization** | `serde` + `serde_json` | Strongly typed GraphQL queries, mutations, and JSON export. |
| **CLI** | *(None needed — pure TUI)* | Zero CLI clutter; all workflows (sync, organize, sort, export) live inside the TUI. |
| **Error Handling** | `thiserror` + `anyhow` | Typed domain errors internally, clean propagation at app boundary. |
| **Auth** | Env (`GITHUB_TOKEN` / `GH_TOKEN`) + `gh auth token` fallback | Zero-config if `gh` CLI is logged in; no tokens ever written to disk. |

*Notice what's NOT here: no SQLite, no ORM, no heavy GraphQL codegen macro crates. Fast builds, tiny binary, GitHub.com is the single source of truth.*

---

## 4. Architecture (Elm-Style / TEA)

Strict separation between **pure state/algorithms** and **GitHub I/O**:

```text
src/
├── main.rs            # Entry point, CLI parsing, terminal lifecycle
├── app/
│   ├── mod.rs
│   ├── state.rs       # AppState, dirty/pending-order state, selections, progress
│   ├── action.rs      # Action enum (Key events + Async GitHub results)
│   └── update.rs      # Pure state transitions: (State, Action) -> (State, Vec<Effect>)
├── ui/
│   ├── mod.rs         # Root layout composer
│   ├── lists_pane.rs  # Left sidebar: Star Lists + counts + dirty (*) indicator
│   ├── repos_pane.rs  # Main pane: Repos in active list + pending reorder indicators
│   ├── detail_pane.rs # Bottom bar: description, topics, list memberships, URL
│   ├── modal.rs       # Modals: Manage Lists, Sort Picker, Confirm Push, Export, Help
│   └── theme.rs       # Clean, accessible color palette
├── github/
│   ├── mod.rs
│   ├── auth.rs        # Token resolution (env -> `gh auth token`)
│   ├── client.rs      # Async GraphQL client + pagination + rate-limit tracking
│   ├── queries.rs     # GraphQL queries & mutations
│   └── sync_order.rs  # Minimal-diff reorder planner + paced sequential executor
├── export/
│   ├── mod.rs         # Export lists to Markdown (awesome-list) or JSON
└── domain/
    ├── mod.rs
    ├── models.rs      # Repo, StarList, SortMode, SortDirection, ReorderPlan
    └── sort.rs        # Pure sorting, manual reorder, & minimal-diff algorithm (100% unit tested)
```

---

## 5. UX & Keybindings (Vim-Inspired, Discoverable)

### Layout
```text
┌─ Lists (3) ──────────┬─ [Rust TUI] (14 repos) *unsaved order ─────────────┐
│ ▸ All Stars    (142) │ ▸ ratatui/ratatui          12.4k  Rust   2d ago    │
│   Uncategorized (38) │   crossterm-rs/crossterm    3.5k  Rust   1w ago    │
│ ──────────────────── │   tokio-rs/tokio           28.1k  Rust   1d ago    │
│ * Rust TUI *    (14) │   ...                                               │
│   AI Agents     (27) │                                                     │
│   DevTools      (19) │                                                     │
├──────────────────────┴─────────────────────────────────────────────────────┤
│ ratatui/ratatui — A Rust crate for cooking up terminal user interfaces     │
│ Lists: [Rust TUI] [DevTools]  |  Rate Limit: 4980/5000                     │
└─ [j/k] Nav [m] Lists [s] Sort [J/K] Move [P] Push Order [e] Export [?] ────┘
```

### Core Keybindings
| Key | Action |
|---|---|
| `j` / `k` or `↑` / `↓` | Move selection down / up |
| `Tab` / `h` / `l` | Switch focus between Lists pane and Repos pane |
| `Space` | Toggle multi-select on repos (for batch list assignment) |
| `m` | Open **Manage Lists** modal (assign/unassign repo(s) to single or multiple lists) |
| `s` | Open **Sort Picker** (Stars, Updated, Name, Language, Starred Date) — stages new order |
| `S` | Reverse current list order — stages new order |
| `J` / `K` | Move repo down / up within list — stages new order |
| `P` | **Push staged order to GitHub.com** (shows mutation count preview & confirm) |
| `u` | Undo / discard unstaged local reorder for current list |
| `/` | Fuzzy filter repos in current view |
| `n` / `R` / `D` | Create / Rename / Delete a Star List (when Lists pane is focused) |
| `e` | Export current list (or all lists) to Markdown or JSON |
| `o` | Open selected repo in default browser |
| `r` | Refresh / re-fetch from GitHub.com |
| `?` | Toggle help overlay |
| `q` | Quit (warns if there is an unpushed list order) |

---

## 6. Phased Delivery Roadmap

### Phase 1 — Foundation, GraphQL Client & Order Spike
- [ ] Initialize Cargo project (`gh-starry`) with strict `[lints.clippy]` and lean `[profile.release]`.
- [ ] Implement GitHub auth resolution (`GITHUB_TOKEN` / `GH_TOKEN` / `gh auth token`).
- [ ] Build GraphQL client to fetch all Star Lists + all Starred Repos (paginated) + rate limit status.
- [ ] **Verification Spike**: Confirm exact GitHub.com Star List ordering behavior & minimum pacing delay on a real test list.
- [ ] Render 2-pane TUI (Lists + Repos) with navigation and live refresh.

### Phase 2 — Organizing Repos Across Lists
- [ ] Implement GraphQL mutations (`updateUserListsForItem`, `createUserList`, `updateUserList`, `deleteUserList`).
- [ ] Build **Manage Lists** multi-select modal (assign/unassign repo(s) to 1 or more lists).
- [ ] Support batch operations via `Space` multi-select.
- [ ] Clean error reporting & toast notifications.

### Phase 3 — Sorting & Pushing Order to GitHub.com
- [ ] Implement all sort modes (`Stars`, `Updated`, `Name`, `Language`, `StarredAt`) + reverse (`S`) + manual reorder (`J`/`K`).
- [ ] Implement **Minimal-Diff Reorder Planner** (pure function, heavily unit-tested with edge cases).
- [ ] Build **Confirm Push (`P`)** modal with mutation count, rate-limit check, and live progress bar during sequential execution.
- [ ] Safe rollback/re-sync on partial failure + unsaved-order warning on quit.

### Phase 4 — Export & Polish
- [ ] Export current list or all lists to Markdown (awesome-list style) and JSON directly from the TUI (`e`).
- [ ] Fuzzy search (`/`) across repo name, description, topics, and language.
- [ ] Open in browser (`o`).
- [ ] Full quality pass: `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`, `cargo deny check`.

---

## 7. Decisions Locked In
- **App Name**: `gh-starry` (standalone Rust binary, also `gh` extension compatible).
- **Source of Truth**: GitHub.com directly (no local SQLite database).
- **Scope**: Everything lives inside the TUI (no CLI subcommands/flags for export).
- **List CRUD**: Full create / rename / delete of Star Lists inside the TUI (`n` / `R` / `D`).
- **Sorting**: Dynamic sort + manual reorder staged in memory, pushed to GitHub.com via minimal-diff `updateUserListsForItem` mutations (`P`).

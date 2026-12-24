# Tasks: Status Bar Coordination & Spurious Feedback Fixes

**Input**: Design documents from `specs/020-status-bar-reorder-coordination/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `quickstart.md`

## Phase 1: User Story 1 — Non-Redundant Persistent vs. Transient State Indicators (Priority: P1)

**Goal**: Enforce the Hybrid ownership model so list-scoped persistent state (`*unsaved`, sort badge, `[/filter]`, `[N selected]`) is rendered exclusively on the Repositories pane bottom-left border, while the top status bar renders only transient feedback (toasts, action pulses, idle `READY`) plus global sync/error status (`SyncStatus::Syncing`, `SyncStatus::Error`).

**Independent Test**: Stage an unsaved reorder, apply a filter, and select multiple repositories; verify the top status bar displays idle `READY` (no `● UNSAVED ORDER`, `● N SELECTED`, or `● FILTERED` pills) while the Repositories pane bottom-left border displays `*unsaved`, `[/filter]`, and `[N selected]`.

- [x] T001 [US1] Remove duplicate list-scoped mode pills (`● N SELECTED`, `● UNSAVED ORDER`, `● FILTERED`) from the top status bar idle fallback in `src/ui/header.rs` so Priority 5 always renders `build_idle_ready_line` while preserving Priority 1–4 (`SyncStatus::Syncing`, `Toast`, `action_pulse`, `SyncStatus::Error`) per `data-model.md`
- [x] T002 [US1] Update header unit tests in `src/ui/header.rs` (including `header_renders_mode_badges_for_selection_and_unsaved_order`) to assert the Hybrid ownership model: list-scoped persistent states do not appear in the top status bar, while `SyncStatus::Syncing`, `Toast`, `action_pulse`, `SyncStatus::Error`, and idle `READY` render in priority order
- [x] T003 [P] [US1] Normalize Repositories pane bottom-left badges in `src/ui/repos_pane.rs` (`*unsaved` → `*Unsaved`, `[N selected]` → `[N Selected]`) and compact sort badges in `src/domain/sort.rs` (`Name A→Z`/`Z→A` → `Name A -> Z`/`Z -> A`, `Lang A→Z`/`Z→A` → `Lang A -> Z`/`Z -> A`), and update unit tests in `src/ui/repos_pane.rs` and `src/domain/sort.rs` (including a narrow-width test verifying `available_right` pagination fallback)

**Checkpoint**: User Story 1 is independently complete and verifiable via `cargo nextest run`.

---

## Phase 2: User Story 2 — Eliminate Spurious Action Feedback on No-Op & Out-of-Context Keystrokes (Priority: P1)

**Goal**: Guard every transient action pulse (`MOVED`, `REORDERED`, `RESET`, `FILTERED`, `FILTER CLEARED`, `SORT`, `THEME`) so it is emitted only when the corresponding state transition actually succeeds.

**Independent Test**: Trigger `Opt+Up`/`Opt+Down` in Views/Lists panes and at list boundaries, `v`/`z` on non-user lists or synced/single-item lists, `ClearFilter` when empty, and `OpenSortPicker`/`OpenThemePicker` followed by cancel; verify `state.animation.action_pulse_ticks == 0` in every no-op case and `> 0` on valid mutations.

- [x] T004 [US2] Change `move_selected_repo`, `reverse_active_list_order`, and `reset_active_list_order` in `src/app/update.rs` to return `bool` (`true` iff state mutated) and guard `trigger_pulse("MOVED", 10)`, `trigger_pulse("REORDERED", 10)`, and `trigger_pulse("RESET", 10)` on the returned boolean per `data-model.md`
- [x] T005 [US2] Guard `Action::FilterConfirm` (`trigger_pulse("FILTERED", 10)` only when `!state.filter_query.trim().is_empty()`) and `Action::ClearFilter` (`trigger_pulse("FILTER CLEARED", 10)` only when filter was previously non-empty) in `src/app/update.rs`
- [x] T006 [US2] Remove modal-open `trigger_pulse("SORT", 10)` and `trigger_pulse("THEME", 10)` from `Action::OpenSortPicker` and `Action::OpenThemePicker` in `src/app/update.rs`, and emit them on modal confirmation in `src/app/modal_update.rs` only when a sort is applied or the confirmed theme differs from `previous`
- [x] T007 [US2] Add unit tests in `src/app/update.rs` and `src/app/modal_update.rs` verifying zero spurious pulses for out-of-context (`PaneFocus::Lists`, `PaneFocus::Views`), boundary, non-user-list, already-synced, empty-filter, and cancelled-modal actions, and verifying valid mutations still emit the expected pulse labels

**Checkpoint**: User Story 2 is independently complete and verifiable via `cargo nextest run`.

---

## Phase 3: Polish & Constitution Quality Gates

- [x] T008 Check `src/ui/theme.rs` for any dead code warnings (e.g., unused `unsaved_badge` / `selection_badge` helpers if no longer referenced after T001) and clean up or retain cleanly so `cargo clippy --all-targets -- -D warnings` passes with zero warnings
- [x] T009 Audit and enforce the 3-tier casing formula (FR-008) across `src/ui/header.rs`, `src/ui/repos_pane.rs`, `src/app/update.rs`, `src/app/modal_update.rs`, `src/app/state.rs`, and `src/domain/sort.rs`; document the casing convention in `src/ui/header.rs` and add unit test assertions verifying casing conformance across all three tiers
- [x] T010 Run all four mandatory constitution quality gates: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `cargo machete`

---

## Phase 4: Convergence — Toast TTL & Pulse Coordination (FR-009, SC-006)

- [x] T011 [US1] Add `remaining_ticks: u8` (`15` for `Info`/`Success`, `25` for `Error`) and `Toast::tick(&mut self) -> bool` to `Toast` in `src/app/state.rs`, and decrement/auto-clear `state.toast` on `Action::Tick` in `src/app/update.rs`
- [x] T012 [US2] Clear stale `state.toast` when pulse-only actions (`MOVED`, `FILTERED`, `FILTER CLEARED`) fire in `src/app/update.rs` so active pulses are never shadowed
- [x] T013 Add deterministic unit tests in `src/app/update.rs` and `src/ui/header.rs` verifying `Toast` TTL expiration returns the header to `● Ready`, pressing `v` expires back to `● Ready`, and `MOVED` pulse is visible after a prior toast; re-run all 4 quality gates and update the code graph

---

## Dependencies & Execution Order

- **Phase 1 (US1)** and **Phase 2 (US2)** are independent and can be implemented in parallel (`src/ui/header.rs` vs. `src/app/update.rs` + `src/app/modal_update.rs`).
- **Phase 3 (Polish & Gates)** depends on Phase 1 and Phase 2 completing.
- **MVP Scope**: Phase 1 + Phase 2 together (both P1, small, surgical changes).

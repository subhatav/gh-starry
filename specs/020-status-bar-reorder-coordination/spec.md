# Feature Specification: Status Bar Coordination & Spurious Feedback Fixes

**Feature Branch**: `fix/status-bar-and-reorder-coordination`  
**Created**: 2026-12-24  
**Status**: Clarified  
**Input**: User description: "Coordinate transient status bar messages with persistent indicators and fix spurious action feedback. 1. Audit and eliminate duplicate state messaging between the top status bar and the bottom-left area of the Details pane (for example, `Unsaved order` currently appears in both places). Because the top status bar is transient and overwritten by subsequent actions, design a clear, non-redundant ownership model for persistent vs. transient state indicators and propose options during `clarify` so the user can weigh in. 2. Investigate why pressing `Opt+Up` / `Opt+Down` while focused in the Lists view displays `MOVED` in the status bar, and audit for similar spurious or misleading status messages triggered by no-op or out-of-context keystrokes across panes."

## Clarifications

### Session 2026-12-24

- Q: Which ownership model should govern persistent state indicators (unsaved order, active filter, selection count) versus transient status bar messages? → A: Option C (Hybrid split): the Repositories pane bottom-left border owns all list-scoped persistent state (`*unsaved`, sort badge, `[/filter]`, `[N selected]`); the top status bar owns transient feedback (toasts, action pulses, idle `READY`) plus global sync/error status (`SyncStatus::Syncing`, `SyncStatus::Error`).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Non-Redundant Persistent vs. Transient State Indicators (Priority: P1)

As a `gh-starry` user organizing repositories and staging list reorders, I want persistent state indicators (such as unsaved list order, active filter, and multi-select count) to have a single, unambiguous home so that I never see duplicate labels in both the top status bar and the pane border, and so transient action feedback never hides or competes with persistent state.

**Why this priority**: Duplicate indicators (`● UNSAVED ORDER` in the top status bar and `*unsaved` on the bottom-left border of the Repositories pane above the Details pane, alongside duplicated filter and selection indicators) clutter the interface and create confusion when transient messages overwrite the top bar.

**Independent Test**: Stage an unsaved reorder, apply a filter, and select multiple repositories in a user Star List; verify each persistent state appears in exactly one designated location and remains clear while transient status messages appear and expire.

**Acceptance Scenarios**:

1. **Given** a user Star List with a staged (unsaved) reorder, **When** the TUI is idle, **Then** the unsaved-order state is displayed in its single designated location and is NOT duplicated in both the top status bar and the bottom-left pane border.
2. **Given** a user Star List with an active filter query or multi-selected repositories, **When** the TUI is idle, **Then** each persistent state indicator appears in its single designated location without duplication across the top status bar and pane border.
3. **Given** an active persistent state (unsaved order, active filter, or selection) and a subsequent transient action (e.g., syncing, moving a repo, or receiving a toast), **When** the transient message is displayed and later expires, **Then** the transient message occupies the top status bar cleanly without leaving stale or contradictory persistent state.

---

### User Story 2 - Eliminate Spurious Action Feedback on No-Op & Out-of-Context Keystrokes (Priority: P1)

As a `gh-starry` user navigating across the Views, Lists, and Repositories panes, I want transient action feedback in the status bar (such as `MOVED`, `REORDERED`, `RESET`, `SORT`, `THEME`) to appear only when an action actually succeeds and mutates state, so that pressing out-of-context or no-op keystrokes never displays misleading confirmation messages.

**Why this priority**: Pressing `Opt+Up` / `Opt+Down` while focused in the Lists or Views pane currently flashes `MOVED` in the top status bar even though nothing moved. Similar unconditional feedback occurs for `v` (reverse), `z` (reset), boundary moves, and modal-opening actions.

**Independent Test**: Focus each pane (Views, Lists, Repositories) and trigger reorder, reverse, reset, and boundary-move keystrokes in both valid and invalid contexts; verify that transient action pulses appear only when state actually changes.

**Acceptance Scenarios**:

1. **Given** focus is in the Lists pane (or Views pane), **When** the user presses `Opt+Up` or `Opt+Down`, **Then** no repository is moved and the top status bar MUST NOT display `MOVED`.
2. **Given** focus is in the Repositories pane on the first repository (or last repository), **When** the user presses `Opt+Up` (or `Opt+Down`) at the boundary, **Then** no swap occurs and the top status bar MUST NOT display `MOVED`.
3. **Given** focus is on `All Stars` or `Uncategorized` (or a user Star List with fewer than 2 repositories, or while a filter is active), **When** the user presses `Opt+Up`, `Opt+Down`, `v` (reverse), or `z` (reset), **Then** the top status bar MUST NOT display a `MOVED`, `REORDERED`, or `RESET` action pulse.
4. **Given** a user Star List whose order is already synced with GitHub.com (no staged order and default GitHub order), **When** the user presses `z` (reset), **Then** nothing is reset and the top status bar MUST NOT display `RESET`.
5. **Given** a user Star List with at least 2 repositories, focus in the Repositories pane, and no active filter, **When** the user presses `Opt+Down` on a non-last repository, **Then** the repository moves down and the top status bar displays `MOVED`.

---

### Edge Cases

- **Rapid repeated keystrokes at boundaries**: Holding `Opt+Up` past the top of a list must stop emitting `MOVED` as soon as the item reaches index 0.
- **Sync in progress**: When a background sync is active and blocks reorder/reverse/reset actions, no action pulse (`MOVED`, `REORDERED`, `RESET`) may be triggered.
- **Multiple simultaneous persistent states**: When unsaved order, active filter, and multi-selection are all active simultaneously, the single designated persistent-indicator area must display all active states without overflow or duplication.
- **Filter cleared when already empty**: Pressing `Esc` or clearing an already-empty filter must not emit a spurious `FILTER CLEARED` pulse.
- **Opening modals without applying changes**: Opening a modal (such as Sort or Theme) and cancelling with `Esc` should not leave misleading action-completed feedback if no change was applied.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The application MUST enforce the Hybrid ownership model: the Repositories pane bottom-left border exclusively owns all list-scoped persistent state indicators (`*Unsaved`, sort badge, `[/filter]`, `[N Selected]`), while the top status bar exclusively owns transient feedback (toasts, action pulses, idle constellation line) plus global sync and error status (`SyncStatus::Syncing`, `SyncStatus::Error`). Duplicate list-scoped mode pills (`● UNSAVED ORDER`, `● N SELECTED`, `● FILTERED`) MUST be removed from the top status bar.
- **FR-002**: Transient status bar messages (sync progress, toasts, action pulses, errors) MUST NOT duplicate or contradict persistent state indicators.
- **FR-003**: `Opt+Up` and `Opt+Down` (manual repository reorder) MUST ONLY emit the `MOVED` action pulse when a repository actually changes position in the active user Star List.
- **FR-004**: `v` (reverse order) MUST ONLY emit the `REORDERED` action pulse when the active user Star List order actually changes (i.e., user Star List with at least 2 repositories).
- **FR-005**: `z` (reset order) MUST ONLY emit the `RESET` action pulse when staged or non-default order state is actually cleared.
- **FR-006**: All other transient action pulses across panes (filter apply/clear, sort, theme) MUST ONLY be emitted when the corresponding state transition actually occurs, never on no-op or out-of-context keystrokes.
- **FR-007**: All existing keybinding behaviors, modal workflows, and GitHub mutation safety guarantees MUST remain intact.
- **FR-008**: All status messages, action pulses, toasts, progress/error labels, and pane-border badges MUST follow a consistent, documented 3-tier casing formula:
  1. **Top-bar short status tags & action pulses** (1–2 word fixed-vocabulary mode/action labels, no punctuation): **ALL CAPS** (e.g., `PUSH ACTIVE`, `AUTHENTICATING`, `SIGN IN`, `SYNC ACTIVE`, `MOVED`, `REORDERED`, `RESET`, `SORT`, `THEME`, `FILTERED`, `FILTER CLEARED`).
  2. **Top-bar descriptive messages, spinner progress & errors** (toasts, dynamic progress summaries, error details): **Sentence case** with no trailing period (retaining `...` for active in-progress states and preserving proper nouns/acronyms like `GitHub.com`, `JSON`, `Esc`).
  3. **Pane-border persistent metadata badges** (Repositories pane bottom-left border): **Title Case** consistently across all labels (`Stars ↓`, `Name A -> Z`, `Lang A -> Z`, `Custom`, `*Unsaved`, `[N Selected]`), with spaced ASCII arrows (`A -> Z`, `Z -> A`) matching sort labels and modals (zero unspaced `→` or arbitrary lowercase mixing); user-entered filter queries (`[/query]`) preserve literal user input.
- **FR-009**: Every `Toast` MUST have a deterministic tick-based TTL (`remaining_ticks`: 15 ticks ≈ 3s for `Info`/`Success`, 25 ticks ≈ 5s for `Error`) that decrements on `Action::Tick` and auto-clears `state.toast` upon expiration so the top status bar reliably returns to the idle breathing `● Ready` animation. Pulse-only actions (`MOVED`, `FILTERED`, `FILTER CLEARED`) MUST clear any stale toast when triggered so active pulses are never shadowed.

### Key Entities

- **Persistent State Indicator**: Ongoing workspace state that remains true until explicitly resolved (unsaved staged order, active filter query, multi-selected repository count, active sort order).
- **Transient Status Message**: Short-lived feedback in the top status bar (sync progress spinner, informational/success/error toast, timed action pulse such as `MOVED` / `REORDERED` / `RESET`).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Zero persistent state indicators (`Unsaved order`, active filter, selection count) appear simultaneously in both the top status bar and the bottom-left pane border.
- **SC-002**: 100% of audited no-op and out-of-context keystrokes across Views, Lists, and Repositories panes produce zero spurious action pulses (`MOVED`, `REORDERED`, `RESET`, `FILTERED`, `FILTER CLEARED`).
- **SC-003**: 100% of valid state-mutating actions continue to display accurate, timely transient feedback in the top status bar.
- **SC-004**: All automated unit tests and quality gates pass with zero regressions.
- **SC-005**: 100% of audited status bar labels, action pulses, toasts, and pane-border badges conform to the 3-tier casing formula defined in FR-008, verified by unit tests.
- **SC-006**: Every transient `Toast` auto-expires after its TTL ticks and returns the top status bar to `● Ready`, and subsequent pulse-only actions (`MOVED`, `FILTERED`, `FILTER CLEARED`) are never shadowed by a prior toast.

## Assumptions

- The "bottom-left area of the Details pane" referenced in the user request corresponds to the bottom-left border badges of the Repositories pane directly above the Details pane (`*unsaved`, `[/filter]`, `[N selected]`, and sort order badge), as the Details pane itself displays repository metadata and the bottom keybinding ribbon.
- Existing tests covering header rendering and update state transitions will be updated to match the chosen ownership model and guarded pulse behavior.

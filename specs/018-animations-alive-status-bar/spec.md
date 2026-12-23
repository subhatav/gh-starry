# Feature Specification: Lively TUI Animations, Alive Status Bar, Unified Modals & Quit Confirmation

**Feature Branch**: `feat/animations-and-alive-status-bar`
**Created**: 2026-12-22
**Status**: Draft
**Input**: User description: "Lively TUI animations, redesigned alive status bar, unified modal look-and-feel, and quit confirmation"

## Clarifications

### Session 2026-12-22

- Q: When should the quit-confirmation modal appear, and what panic-exit gesture should immediately exit? → A: Confirm on `q` only when unsaved/staged changes or active sync/push exist (otherwise quit immediately); panic-exit via second `q` while the modal is open or `Ctrl+C`.
- Q: What ambient visual style and tick cadence should drive the alive top status bar and subtle TUI animations? → A: Adaptive tick cadence (200ms idle / 80ms active) driving a calm idle `● Ready` indicator whose dot softly breathes between `animation_accent` and `muted` (~800ms per half-cycle), a crisp static brand motif (`* gh-starry`), and a live state pill (braille spinner during sync/save, compact `● PUSH ACTIVE` pill during `PushInProgress` without duplicating the modal's progress counter, and brief action pulses on user actions).
- Q: What standardized footer layout (single-line vs. multi-line) and key-hint styling convention should all modals adopt? → A: Adaptive single-line footer that auto-wraps cleanly to balanced multi-line when narrow, separated from the modal body by a subtle top divider (`─`), using bracketed keycaps (`[Enter]`, `[Esc]`, etc.) with semantic key-hint colors and clear primary/destructive vs. secondary/navigation visual hierarchy.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Redesigned Alive Top Status Bar (Priority: P1)

As a developer using `gh-starry`, I want the top status bar to feel continuously alive with subtle ambient motion and clear real-time reflections of my active actions and background operations, so the application immediately communicates responsiveness and current state at a glance.

**Why this priority**: The top status bar is always visible across every screen and state, making it the primary visual anchor for responsiveness, sync/push activity, and application liveness.

**Independent Test**: Launch the TUI in idle, syncing, filtering, reordering, and pushing states; verify the top status bar exhibits continuous ambient motion while clearly displaying active user actions and background states in real time across terminal widths.

**Acceptance Scenarios**:

1. **Given** the TUI is open and idle, **When** time advances, **Then** the top status bar displays continuous, subtle ambient motion using the active theme's animation accent and semantic tokens without distracting from pane content.
2. **Given** a background operation (e.g., initial sync, manual refresh, or list push) is running, **When** the status bar renders, **Then** the status bar visibly transitions to reflect the active background state and progress in real time.
3. **Given** the user performs an interactive action (e.g., changing focus, sorting, filtering, switching themes, or staging list reorders), **When** the action occurs, **Then** the status bar reflects the active state/feedback clearly and smoothly returns to its ambient idle presentation once transient feedback expires.
4. **Given** the user resizes the terminal to narrow or wide dimensions, **When** the status bar renders, **Then** it remains legible, properly aligned, and free of clipped or garbled characters.

---

### User Story 2 - Subtle, High-Performance TUI Animations & Non-Blocking Modals (Priority: P1)

As a developer using `gh-starry`, I want subtle, responsive TUI animations that keep the interface feeling lively without degrading frame performance or wasting CPU/memory, and I want opening any modal to never freeze background ticks, spinners, or animations.

**Why this priority**: Freezing animations or spinners whenever a modal opens makes the TUI feel hung or unresponsive, especially during confirmation or progress modals. High-performance rendering ensures smooth motion even on large star lists.

**Independent Test**: Open every modal (push confirmation, push-in-progress, sync/account auth, list form, sort picker, theme picker, help, details, quit confirmation) while background ticks and animations are running; verify that animations, spinners, and the alive status bar continue advancing smoothly without freezing, and that steady-state rendering avoids unnecessary per-frame allocations.

**Acceptance Scenarios**:

1. **Given** the TUI is running with ambient status bar motion and/or active spinners, **When** the user opens any modal dialog (including confirmation, picker, detail, help, or progress modals), **Then** background ticks, spinners, and status bar animations continue advancing smoothly without pausing or freezing.
2. **Given** a background operation (e.g., push in progress or sync) is running while a modal is open, **When** progress updates arrive or ticks advance, **Then** both the modal's own progress/spinner visuals and the underlying alive status bar update in real time.
3. **Given** the TUI is rendering at its configured animation tick cadence, **When** frames are drawn repeatedly in steady state, **Then** frame rendering remains responsive with low CPU and memory overhead and avoids unnecessary per-frame heap allocations in the hot render path.
4. **Given** the user switches between any of the supported dark and light themes, **When** animations render, **Then** all animated elements use the active theme's animation accent and semantic tokens so contrast remains legible in both dark and light palettes.

---

### User Story 3 - Unified Modal Look-and-Feel (Priority: P2)

As a developer using `gh-starry`, I want every modal dialog across the application to share a consistent, polished visual design—borders, spacing, title formatting, single-line vs. multi-line action/button footers, and uniform key-hint colors—so the entire TUI feels cohesive and predictable.

**Why this priority**: Currently modals across the app have accumulated slight inconsistencies in footer layout, key-hint styling (e.g., `Enter` color/emphasis), spacing, and borders. Standardizing them via shared modal styling/components eliminates visual drift and simplifies maintenance.

**Independent Test**: Open each modal in the application (account auth, list form, delete list confirmation, push confirmation, push in progress, sort picker, theme picker, list detail, repo detail, help, export, quit confirmation) and inspect their borders, padding, title bar, body spacing, and action/button footers against the shared modal design contract.

**Acceptance Scenarios**:

1. **Given** any modal dialog in the application is opened, **When** it renders, **Then** its border style, title treatment, inner padding, and background surface follow the shared modal layout contract and semantic theme tokens.
2. **Given** any modal with action hints or buttons in its footer, **When** it renders, **Then** key hints (such as `Enter`, `Esc`, `y`/`n`, navigation keys) use uniform styling and semantic colors across all modals.
3. **Given** modals with short action sets vs. longer/wrapped action sets, **When** they render, **Then** they follow a consistent single-line vs. multi-line footer layout rule with uniform spacing and alignment.

---

### User Story 4 - Quit Confirmation with Panic-Exit Escape Hatch (Priority: P2)

As a developer using `gh-starry`, I want a quit-confirmation modal that protects me from accidental exits while providing an intuitive escape hatch so that if I am in "panic mode" I can exit immediately without feeling trapped by the dialog.

**Why this priority**: Accidental `q` presses can lose context or staged work, but a confirmation dialog that blocks rapid exit frustrates terminal users who expect immediate termination when they really mean to quit.

**Independent Test**: Trigger quit under normal and panic-exit flows; verify the quit confirmation modal appears under the configured trigger condition, allows canceling back to the app, allows confirming exit, and honors the panic-exit gesture for immediate exit without getting trapped.

**Acceptance Scenarios**:

1. **Given** there are no unsaved/staged changes and no active sync or push, **When** the user presses `q`, **Then** the application exits immediately without showing a confirmation modal.
2. **Given** there are unsaved/staged changes or an active sync/push, **When** the user presses `q`, **Then** a standardized quit-confirmation modal appears warning about the unsaved/active state and clearly showing how to confirm (`Enter`/`y`), cancel (`Esc`/`n`), or panic-exit (second `q` or `Ctrl+C`).
3. **Given** the quit-confirmation modal is open, **When** the user presses `Esc` or `n`, **Then** the modal closes cleanly and returns the user to their previous state without losing staged changes.
4. **Given** the quit-confirmation modal is open, **When** the user presses `q` a second time or `Ctrl+C` (or presses `Ctrl+C` at any time), **Then** the application exits immediately and cleanly restores terminal state without trapping the user in the dialog.

---

### Edge Cases

- **Narrow terminals**: Status bar ambient motion and modal footers must degrade gracefully without panicking or wrapping into broken layouts when terminal width is small (e.g., 60–80 columns).
- **Modal opened during active background sync or push**: Opening, interacting with, or closing a modal must never drop background messages, stall progress updates, or freeze tick-driven animations.
- **Rapid key presses during quit confirmation**: Repeated quit key presses or panic-exit shortcuts must be handled deterministically without leaving the terminal in raw mode.
- **Light and dark themes**: Animation accents and modal key-hint colors must remain readable and distinct across all 4 built-in themes (GitHub Dark, GitHub Light, Gruvbox Dark, Gruvbox Light).
- **Zero-change / idle state**: Ambient animations must remain subtle and low-CPU when idle so they do not spike CPU usage or cause visual fatigue.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The application MUST drive continuous, subtle TUI animations using an adaptive tick cadence (**200ms** when idle, **80ms** when active during sync/push/action pulses) that preserves high frame performance and low CPU/memory overhead, avoiding unnecessary per-frame heap allocations in the render loop.
- **FR-002**: All animated elements MUST derive their colors from `ThemePalette::animation_accent` and existing semantic theme tokens so animations adapt cleanly across all dark and light themes.
- **FR-003**: The top status bar MUST be redesigned as the most visually alive element of the UI, combining (a) a crisp static brand motif (`* gh-starry`), (b) a live state pill showing a smooth braille spinner during sync or save, a compact non-redundant `● PUSH ACTIVE` pill while `PushInProgress` is open, and brief action pulses on user actions (filtering, sorting, theme switching, staged changes), and (c) a calm idle `● Ready` pill whose dot softly breathes between `animation_accent` and `muted`, all rendered with `ThemePalette::animation_accent` and existing semantic tokens.
- **FR-004**: Opening any modal dialog MUST NOT block or freeze background ticks, spinners, progress indicators, or status bar animations.
- **FR-005**: All modals across the application MUST be audited and standardized using shared modal styling/layout components covering borders, title presentation, inner spacing, a subtle top divider (`─`) separating body from footer, an adaptive single-line footer that auto-wraps cleanly to balanced multi-line when narrow, and bracketed keycaps (`[Enter]`, `[Esc]`, etc.) with semantic key-hint colors (primary confirm in accent bold, destructive confirm in danger bold, cancel in muted bold, navigation in secondary/info) establishing clear primary/destructive vs. secondary/navigation hierarchy.
- **FR-006**: Pressing `q` MUST exit immediately when there are no unsaved/staged changes and no active sync/push. When unsaved/staged changes or an active sync/push exist, pressing `q` MUST open a standardized quit-confirmation modal that allows confirming (`Enter`/`y`), canceling (`Esc`/`n`), or panic-exiting immediately via a second `q` while the modal is open or `Ctrl+C` at any time.
- **FR-007**: All animation state transitions, modal state transitions, and quit-confirmation / panic-exit transitions MUST remain pure and unit-testable within the Elm-style architecture (`State -> Action -> update() -> view()`).

### Key Entities

- **AnimationState**: Pure, lightweight tick/phase state tracked in `AppState` (e.g., frame counter / phase index and transient action pulse state) updated on `Action::Tick` regardless of whether a modal is open.
- **StatusBarPresentation**: Visual representation of the top status bar combining ambient motion, active background operation state, and transient user action feedback.
- **SharedModalChrome**: Reusable modal styling/layout specification defining consistent borders, padding, title formatting, footer layout (single-line vs. multi-line), and semantic key-hint styling across all modal variants.
- **QuitConfirmationFlow**: Modal state and keybinding rules governing when quit confirmation appears, how users confirm or cancel, and how the panic-exit escape hatch exits immediately.

## Assumptions

- Existing semantic theme tokens in `src/ui/theme.rs` (including `ThemePalette::animation_accent` and the 4 dark/light palettes) are already in place from Slice 3 and should be leveraged rather than introducing a parallel color system.
- The application's Elm-style architecture (`src/app/state.rs`, `src/app/action.rs`, `src/app/update.rs`, `src/app/modal_update.rs`) and `ratatui` + `crossterm` rendering stack remain unchanged.
- No new external dependencies are required unless strictly justified under the Lean Footprint constitution principle.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Opening any modal in the application produces zero freeze in status bar animations, spinners, or background progress updates—ticks continue advancing on every tick interval while any modal is open.
- **SC-002**: 100% of modals in the application use the shared modal styling/layout components and pass visual/structural consistency checks for borders, spacing, footer layout, and uniform key-hint colors across all 4 built-in themes.
- **SC-003**: Users can trigger quit confirmation, cancel cleanly, confirm exit, or execute the panic-exit escape hatch to exit immediately with clean terminal restoration in 100% of tested scenarios.
- **SC-004**: Steady-state TUI rendering with active animations remains responsive with low CPU/memory overhead and passes all four mandatory project quality gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo machete`).

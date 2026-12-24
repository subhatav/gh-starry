# Feature Specification: Popular Themes & Semantic Theme Tokens

**Feature Branch**: `feat/popular-themes`

**Created**: 2026-12-22

**Status**: Draft

**Input**: User description: "Theme system with popular dark and light palettes. Replace the current default color scheme with a polished, visually appealing theme palette. Introduce a small, curated set of popular themes (at most 4–5, e.g. GitHub, GruvBox), each supporting both Dark and Light variants. Centralize styling through semantic theme tokens so panes, modals, status indicators, and upcoming animations/mouse states stay consistent across themes. Leave final theme selection, switching UX, and persistence choices for clarify so the user can weigh in."

## Clarifications

### Session 2026-12-22

- Q: Which curated set of popular themes (each with Dark and Light variants) and which default startup theme should `gh-starry` ship with? → A: **GitHub** (default: **GitHub Dark**) and **GruvBox**, each supporting both Dark and Light variants (2 themes × 2 variants = 4 palettes total).
- Q: How should users switch themes and Dark/Light variants inside the TUI? → A: Theme Picker modal opened via `t` with live preview and 2D navigation: `↑`/`↓` (or `j`/`k`) selects the theme family (GitHub, GruvBox), `←`/`→` (or `h`/`l`) toggles the variant (Dark / Light), `Enter` confirms, and `Esc` reverts to the previous theme and variant.
- Q: How should the user's selected theme and Dark/Light variant be persisted across sessions? → A: Session-only for now (zero disk writes; the application always starts with GitHub Dark).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Polished Default Theme on Startup (Priority: P1)

When a user launches `gh-starry`, the interface renders with a cohesive, polished default color palette instead of raw default terminal colors. Every surface—top header bar, navigation sidebar, repository table, details pane, modals, badges, status indicators, and bottom keybinding ribbon—shares a harmonious visual hierarchy with clear contrast between focused, unfocused, selected, muted, and alert states.

**Why this priority**: Every user experiences the default theme immediately on startup. Replacing raw ANSI defaults with a cohesive semantic palette delivers immediate visual polish and establishes the token foundation for all other themes.

**Independent Test**: Launch the application without selecting any theme and inspect every primary view (header, sidebar, repository list, details pane, help modal, confirmation modal, and status badges). Verify that all elements render using the default curated theme palette with legible contrast and no leftover hardcoded raw colors.

**Acceptance Scenarios**:

1. **Given** the user launches the application for the first time, **When** the main interface renders, **Then** all panes, borders, highlights, badges, and status messages use the default curated theme palette rather than hardcoded raw terminal colors.
2. **Given** the user navigates between panes and opens modals, **When** focus changes between active and inactive panes or modal overlays open, **Then** focused borders, unfocused borders, active row highlights, inactive row highlights, and modal frames all reflect distinct, legible semantic roles from the active theme.

---

### User Story 2 - Curated Popular Themes in Dark and Light Variants (Priority: P1)

A user working in either a dark or light terminal environment can switch between a small, curated set of popular developer themes (at most 4–5 themes), with each theme offering both a Dark and a Light variant. Switching themes updates the entire interface immediately without restarting the application or losing current navigation state, filters, or staged reorder changes.

**Why this priority**: Developers work across diverse terminal color schemes and ambient lighting conditions. Providing both Dark and Light variants of familiar, widely loved themes ensures readability and personalization without overwhelming the user with dozens of choices.

**Independent Test**: Switch through every curated theme and both its Dark and Light variants while browsing lists, viewing repository details, and triggering status toasts. Verify that each variant updates all UI regions consistently and preserves current application state.

**Acceptance Scenarios**:

1. **Given** the user is using the application in a dark terminal, **When** they select a curated Dark theme variant, **Then** the entire interface immediately updates to that theme's Dark palette while preserving the currently selected list, repository, filter query, and staged changes.
2. **Given** the user is using the application in a light terminal, **When** they select a curated Light theme variant, **Then** all foreground text, muted metadata, highlights, badges, and status indicators remain legible against a light surface with appropriate contrast.
3. **Given** the user switches between any two themes or variants, **When** the switch completes, **Then** no visual artifacts or stale colors from the previous theme remain on screen.

---

### User Story 3 - Semantic Token Consistency Across Current & Future UI States (Priority: P2)

All UI surfaces—including panes, borders, selection highlights, badges, status indicators, modals, ribbons, and upcoming interactive states such as hover/mouse feedback and subtle animations—derive their appearance exclusively from a centralized set of semantic theme tokens rather than scattered ad-hoc color values.

**Why this priority**: Centralizing styling behind semantic tokens prevents visual drift across screens, makes adding or refining themes low-risk, and ensures upcoming features (mouse hover/active states, animations) automatically inherit theme consistency.

**Independent Test**: Audit all UI views and interactive states across at least one Dark and one Light theme variant to verify that every visible element resolves through semantic tokens and that hover/focus/active/animation accent tokens are defined for every theme variant.

**Acceptance Scenarios**:

1. **Given** any curated theme variant is active, **When** the user views any pane, modal, badge, toast, or keybinding ribbon, **Then** every visual element is styled from the active theme's semantic token set with no hardcoded standalone colors.
2. **Given** a new interactive state (such as a hovered row, active press state, or subtle progress/pulse accent) is rendered, **When** the active theme changes, **Then** that state's colors automatically adapt via its semantic token without per-component theme branching.

---

### Edge Cases

- What happens when the terminal does not support 24-bit truecolor (e.g., 256-color or basic 16-color terminal)? The theme system should degrade gracefully or maintain readable contrast without crashing or rendering invisible text.
- What happens when the user opens the theme switcher while a background sync is in progress? Switching themes is a purely local UI presentation change (not a GitHub mutation), so it should remain safe and non-destructive without interfering with sync state.
- What happens when the terminal window is too small and displays the "Terminal too small" fallback screen? That fallback screen should still use the active theme's semantic error and muted tokens.
- What happens when a user cancels out of theme selection in the Theme Picker modal via `Esc`? The interface cleanly reverts to the previously active theme and variant with no lingering partial state.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST replace the existing raw default color scheme with **GitHub Dark** as the default startup theme.
- **FR-002**: The system MUST provide a curated set of 2 popular developer themes — **GitHub** and **GruvBox** — where every theme provides both a Dark variant and a Light variant (4 total palettes: GitHub Dark, GitHub Light, GruvBox Dark, GruvBox Light).
- **FR-003**: The system MUST define a centralized set of semantic theme tokens covering:
  - Surfaces and canvas (primary background/surface, elevated modal surface, subtle/muted surface)
  - Typography (primary text, secondary/muted text, inverted/on-accent text)
  - Borders and chrome (focused border, unfocused border, modal border)
  - Selection and navigation (focused selection highlight, unfocused selection highlight, keybinding hint accent)
  - Semantic status (info/loading, success, warning/unsaved, error/destructive)
  - Badges and pills (stars badge, language badge, topic badge, list membership badge, selection mode pill, unsaved order pill)
  - Future-ready interactive states (hover/pointer highlight, active/pressed state, subtle animation/progress accent)
- **FR-004**: Every UI surface in the application (header bar, views/lists sidebar, repository table, details pane, all modals, toasts, keybinding ribbon, and small-terminal fallback) MUST resolve its colors exclusively through the active theme's semantic tokens.
- **FR-005**: Users MUST be able to open a Theme Picker modal via `t` to switch themes and variants at runtime with live preview: `↑`/`↓` (and `j`/`k`) selects the theme family (GitHub, GruvBox), `←`/`→` (and `h`/`l`) switches between Dark and Light variants, `Enter` confirms the selection, and `Esc` cancels and reverts to the previously active theme and variant without restarting the application.
- **FR-006**: Switching themes MUST preserve all current application state, including active view/list selection, selected repository, active filter/search query, scroll positions, and any staged unsaved reorder changes.
- **FR-007**: Theme selection MUST be session-only with zero disk writes; every launch MUST start with **GitHub Dark** as the active theme.
- **FR-008**: Every theme variant (both Dark and Light) MUST maintain readable foreground-to-background contrast for primary text, muted metadata, focused/unfocused highlights, badges, and status messages.
- **FR-009**: Theme selection and token resolution MUST be deterministic and testable without requiring a live terminal or network connection.

### Key Entities

- **Theme Family**: A named, recognizable developer color palette (e.g., GitHub, GruvBox) that groups a Dark variant and a Light variant under a single user-facing identity.
- **Theme Variant**: A concrete appearance mode (`Dark` or `Light`) of a Theme Family that supplies values for every semantic token.
- **Semantic Token Set**: The complete, named collection of UI color/style roles (surfaces, text, borders, highlights, statuses, badges, and interactive/animation states) consumed by all views.
- **Theme Selection State**: The currently active Theme Family and Variant in the running session (and, if applicable, any previewed theme during selection).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of visible UI components (panes, modals, header, ribbon, badges, toasts, fallback view) render using semantic theme tokens, with zero hardcoded standalone color values remaining in view code.
- **SC-002**: All 3 curated themes (GitHub, GruvBox) provide both a Dark and a Light variant (4 palettes total), and switching to any variant updates the full interface within a single render frame (< 50 ms perceived latency).
- **SC-003**: Users can discover and switch to a different theme or Dark/Light variant in 3 or fewer keystrokes without losing their current list, repository selection, or staged reorder state.
- **SC-004**: All automated theme resolution, variant switching, and fallback checks pass deterministically in headless tests without requiring a TTY or network access.

## Assumptions

- `gh-starry` remains a pure TUI application with no new CLI subcommands or CLI flags required for theme switching.
- Theme switching is purely a local presentation concern and does not trigger any GitHub API calls or affect staged reorder mutations.
- Semantic tokens for upcoming mouse/hover states and subtle animations are defined and populated for all curated themes now so future slices can consume them without refactoring the theme contract.
- The curated theme roster is intentionally scoped to 2 themes (GitHub, GruvBox — 4 total palettes across Dark and Light, defaulting to GitHub Dark) to keep the UI focused and maintainable. Inactive pane titles use `text_muted` across all themes/variants for balanced readability.

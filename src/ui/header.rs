use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::{AppState, ModalState, SyncStatus, ToastKind};
use crate::domain::RateLimit;
use crate::ui::theme::ThemePalette;

const STAR_SHIMMER_FRAMES: &[&str] = &["*", "+", "⋆", "·", "⋆", "+"];

/// Returns the current shimmering star glyph for the brand motif (zero allocations).
#[must_use]
pub fn shimmer_star(tick: u64) -> &'static str {
    let idx =
        usize::try_from(tick % u64::try_from(STAR_SHIMMER_FRAMES.len()).unwrap_or(1)).unwrap_or(0);
    STAR_SHIMMER_FRAMES.get(idx).copied().unwrap_or("*")
}

/// Builds the calm idle `● Ready` indicator where only the dot softly breathes
/// between `animation_accent` and `muted` (~800ms per half-cycle at 200ms idle cadence).
#[must_use]
pub fn build_idle_ready_line(tick: u64, palette: &ThemePalette) -> Line<'static> {
    let dot_style = if (tick / 4).is_multiple_of(2) {
        palette.animation_accent_style()
    } else {
        palette.muted()
    };
    Line::from(vec![
        Span::styled("●", dot_style),
        Span::styled(" Ready", palette.muted()),
    ])
}

/// Formats the GitHub API rate-limit indicator responsively based on available terminal width
/// so it never overflows or clips off-screen at any usable width (`>= 60` columns).
#[must_use]
pub fn format_rate_limit(
    rate_limit: Option<&RateLimit>,
    area_width: u16,
    palette: &ThemePalette,
) -> (String, Style) {
    match rate_limit {
        Some(rl) if rl.remaining == 0 => {
            let text = if area_width >= 95 {
                format!("Rate Limit EXHAUSTED (0/{})", rl.limit)
            } else {
                format!("RL EXHAUSTED 0/{}", rl.limit)
            };
            (text, palette.error_style())
        }
        Some(rl) => {
            let text = if area_width >= 90 {
                format!("Rate Limit: {}/{}", rl.remaining, rl.limit)
            } else if area_width >= 72 {
                format!("RL: {}/{}", rl.remaining, rl.limit)
            } else if rl.limit >= 1000 && rl.limit.is_multiple_of(1000) {
                format!("{}/{}k", rl.remaining, rl.limit / 1000)
            } else {
                format!("{}/{}", rl.remaining, rl.limit)
            };
            (text, palette.muted())
        }
        None => {
            let text = if area_width >= 90 {
                "Rate Limit: --".to_owned()
            } else {
                "RL: --".to_owned()
            };
            (text, palette.muted())
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StatusVisualKind {
    Loading { spinner: &'static str },
    Info,
    Success,
    Error,
}

fn format_status_line(
    kind: StatusVisualKind,
    message: &str,
    palette: &ThemePalette,
) -> Line<'static> {
    let trimmed = message.trim();
    let clean = if trimmed.ends_with("...") {
        trimmed
    } else {
        trimmed.trim_end_matches('.')
    };
    let (prefix, style) = match kind {
        StatusVisualKind::Loading { spinner } => (spinner, palette.loading_style()),
        StatusVisualKind::Info => ("●", palette.loading_style()),
        StatusVisualKind::Success => ("+", palette.success_style()),
        StatusVisualKind::Error => ("x", palette.error_style()),
    };
    Line::from(Span::styled(format!("{prefix} {clean}"), style))
}

/// Renders the 3-zone top status bar (brand, transient/global status, rate limit).
#[allow(clippy::too_many_lines)]
pub fn render(frame: &mut Frame, area: Rect, state: &AppState, palette: &ThemePalette) {
    let mut left_spans = vec![
        Span::raw(" "),
        Span::styled(
            shimmer_star(state.animation.tick),
            palette.animation_accent_style(),
        ),
        Span::styled(" gh-starry", palette.header_title()),
    ];
    let mut left_len = " * gh-starry".chars().count();
    if let Some(login) = &state.viewer_login {
        let user_text = format!(" · @{login}");
        left_len = left_len.saturating_add(user_text.chars().count());
        left_spans.push(Span::styled(user_text, palette.header_user()));
    }

    let (rl_text, rl_style) = format_rate_limit(state.rate_limit.as_ref(), area.width, palette);
    let right_display = format!("{rl_text} ");
    let right_len = u16::try_from(right_display.chars().count()).unwrap_or(u16::MAX);
    let left_w = u16::try_from(left_len)
        .unwrap_or(u16::MAX)
        .min(area.width.saturating_sub(right_len));

    let zones = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(left_w),
            Constraint::Min(0),
            Constraint::Length(right_len),
        ])
        .split(area);

    frame.render_widget(
        Paragraph::new(Line::from(left_spans)).style(palette.surface_style()),
        zones[0],
    );

    let center_line = if matches!(&state.modal, ModalState::PushInProgress(_)) {
        format_status_line(StatusVisualKind::Info, "PUSH ACTIVE", palette)
    } else if matches!(
        &state.modal,
        ModalState::AccountAuth {
            validating: true,
            ..
        }
    ) {
        format_status_line(StatusVisualKind::Info, "AUTHENTICATING", palette)
    } else if matches!(
        &state.modal,
        ModalState::AccountAuth {
            validating: false,
            ..
        }
    ) && state.viewer_login.is_none()
    {
        format_status_line(StatusVisualKind::Info, "SIGN IN", palette)
    } else if state.mutation_in_flight {
        format_status_line(
            StatusVisualKind::Loading {
                spinner: state.spinner_glyph(),
            },
            "Saving...",
            palette,
        )
    } else if state.sync_status == SyncStatus::Loading {
        if state.has_synced_once {
            let summary = state.sync_progress.as_ref().map_or_else(
                || "Syncing...".to_owned(),
                crate::domain::SyncProgress::format_summary,
            );
            format_status_line(
                StatusVisualKind::Loading {
                    spinner: state.spinner_glyph(),
                },
                &summary,
                palette,
            )
        } else {
            format_status_line(StatusVisualKind::Info, "SYNC ACTIVE", palette)
        }
    } else if let Some(toast) = &state.toast {
        let kind = match toast.kind {
            ToastKind::Info => StatusVisualKind::Info,
            ToastKind::Success => StatusVisualKind::Success,
            ToastKind::Error => StatusVisualKind::Error,
        };
        format_status_line(kind, &toast.message, palette)
    } else if state.animation.action_pulse_ticks > 0
        && let Some(label) = state.animation.active_action_label
    {
        Line::from(vec![
            Span::styled(
                shimmer_star(state.animation.tick),
                palette.animation_accent_style(),
            ),
            Span::raw(" "),
            Span::styled(label, palette.animation_accent_style()),
        ])
    } else if let SyncStatus::Error(msg) = &state.sync_status {
        format_status_line(StatusVisualKind::Error, &format!("Error: {msg}"), palette)
    } else {
        build_idle_ready_line(state.animation.tick, palette)
    };
    frame.render_widget(
        Paragraph::new(center_line)
            .style(palette.surface_style())
            .alignment(Alignment::Center),
        zones[1],
    );

    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(right_display, rl_style)))
            .style(palette.surface_style())
            .alignment(Alignment::Right),
        zones[2],
    );
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::*;
    use crate::app::Toast;

    fn sample_rl(remaining: u32, limit: u32) -> RateLimit {
        RateLimit {
            limit,
            remaining,
            reset_at: "2026-12-21T12:00:00Z".to_owned(),
        }
    }

    #[test]
    fn format_rate_limit_abbreviates_responsively() {
        let rl = sample_rl(4980, 5000);
        assert_eq!(
            format_rate_limit(
                Some(&rl),
                120,
                &crate::ui::theme::palette(crate::domain::ThemeId::default())
            )
            .0,
            "Rate Limit: 4980/5000"
        );
        assert_eq!(
            format_rate_limit(
                Some(&rl),
                80,
                &crate::ui::theme::palette(crate::domain::ThemeId::default())
            )
            .0,
            "RL: 4980/5000"
        );
        assert_eq!(
            format_rate_limit(
                Some(&rl),
                60,
                &crate::ui::theme::palette(crate::domain::ThemeId::default())
            )
            .0,
            "4980/5k"
        );
    }

    #[test]
    fn shimmer_star_and_constellation_wave_progress_across_ticks_and_themes() {
        let s0 = shimmer_star(0);
        let s3 = shimmer_star(3);
        assert_ne!(s0, s3);

        for theme in [
            crate::domain::ThemeId::new(
                crate::domain::ThemeFamily::GitHub,
                crate::domain::ThemeVariant::Dark,
            ),
            crate::domain::ThemeId::new(
                crate::domain::ThemeFamily::GitHub,
                crate::domain::ThemeVariant::Light,
            ),
            crate::domain::ThemeId::new(
                crate::domain::ThemeFamily::Gruvbox,
                crate::domain::ThemeVariant::Dark,
            ),
            crate::domain::ThemeId::new(
                crate::domain::ThemeFamily::Gruvbox,
                crate::domain::ThemeVariant::Light,
            ),
        ] {
            let p = crate::ui::theme::palette(theme);
            let bright = build_idle_ready_line(0, &p);
            let dim = build_idle_ready_line(4, &p);
            assert_eq!(bright.spans[0].style, p.animation_accent_style());
            assert_eq!(dim.spans[0].style, p.muted());
        }
    }

    #[test]
    fn format_rate_limit_handles_exhausted_and_none() {
        let exhausted = sample_rl(0, 5000);
        let p = crate::ui::theme::palette(crate::domain::ThemeId::default());
        assert!(
            format_rate_limit(Some(&exhausted), 120, &p)
                .0
                .contains("EXHAUSTED")
        );
        assert!(
            format_rate_limit(Some(&exhausted), 60, &p)
                .0
                .contains("0/5000")
        );
        assert_eq!(
            format_rate_limit(
                None,
                120,
                &crate::ui::theme::palette(crate::domain::ThemeId::default())
            )
            .0,
            "Rate Limit: --"
        );
        assert_eq!(
            format_rate_limit(
                None,
                60,
                &crate::ui::theme::palette(crate::domain::ThemeId::default())
            )
            .0,
            "RL: --"
        );
    }

    #[test]
    fn unified_status_formatter_omits_brackets_and_trailing_periods() {
        let p = crate::ui::theme::palette(crate::domain::ThemeId::default());
        let saving =
            format_status_line(StatusVisualKind::Loading { spinner: "⠋" }, "Saving...", &p);
        assert_eq!(saving.to_string(), "⠋ Saving...");
        assert!(!saving.to_string().contains('['));

        let info = format_status_line(StatusVisualKind::Info, "Sorted by Name (Z -> A).", &p);
        assert_eq!(info.to_string(), "● Sorted by Name (Z -> A)");

        let success = format_status_line(StatusVisualKind::Success, "Created list \"Rust\"", &p);
        assert_eq!(success.to_string(), "+ Created list \"Rust\"");

        let err = format_status_line(StatusVisualKind::Error, "Error: network timeout.", &p);
        assert_eq!(err.to_string(), "x Error: network timeout");
        assert!(!err.to_string().contains('['));
    }

    #[test]
    fn header_renders_three_zones_without_clipping_at_narrow_width() {
        let mut state = AppState::new();
        state.viewer_login = Some("octocat".to_owned());
        state.rate_limit = Some(sample_rl(4950, 5000));
        state.toast = Some(Toast::success("Synced 42 repositories successfully"));

        let backend = TestBackend::new(60, 1);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal
            .draw(|f| render(f, f.area(), &state, &crate::ui::theme::palette(state.theme)))
            .expect("draw header");

        let line: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect();
        assert!(line.contains("gh-starry"));
        assert!(line.contains("@octocat"));
        assert!(line.contains("4950/5k"));
    }

    #[test]
    fn renders_animated_spinner_and_live_sync_progress() {
        let mut state = AppState::new();
        state.sync_status = SyncStatus::Loading;
        state.spinner_frame = 2;
        state.sync_progress = Some(crate::domain::SyncProgress {
            phase: crate::domain::SyncPhase::FetchingRepos,
            lists_loaded: 4,
            lists_total: Some(12),
            repos_loaded: 140,
            repos_total: None,
        });

        // Initial boot (has_synced_once = false): header must stay clean (no duplicate loader)
        let backend = TestBackend::new(100, 1);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal
            .draw(|f| render(f, f.area(), &state, &crate::ui::theme::palette(state.theme)))
            .expect("draw header");
        let initial_line: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect();
        assert!(!initial_line.contains('⠹'));
        assert!(!initial_line.contains("Star Lists: 4/12"));

        // Background refresh (has_synced_once = true): header shows animated spinner & progress
        state.has_synced_once = true;
        terminal
            .draw(|f| render(f, f.area(), &state, &crate::ui::theme::palette(state.theme)))
            .expect("draw header");
        let line: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect();
        assert!(line.contains('⠹'));
        assert!(line.contains("Star Lists: 4/12"));
        assert!(line.contains("Starred repos: 140 loaded"));
    }

    #[test]
    fn header_omits_duplicate_list_scoped_mode_badges_under_hybrid_ownership() {
        let mut state = AppState {
            viewer_login: Some("octocat".to_owned()),
            rate_limit: Some(sample_rl(4900, 5000)),
            ..Default::default()
        };
        state.lists.push(crate::domain::StarList {
            id: "L1".to_owned(),
            name: "Rust".to_owned(),
            description: None,
            is_private: false,
            repo_ids: vec!["R1".to_owned(), "R2".to_owned()],
        });
        state.selected_sidebar = 2;

        // Selection, Unsaved Order, and Filter all active: owned by repos pane border, not header
        state.selected_repo_ids.insert("R1".to_owned());
        state.selected_repo_ids.insert("R2".to_owned());
        state
            .staged_orders
            .insert("L1".to_owned(), vec!["R2".to_owned(), "R1".to_owned()]);
        state.filter_query = "rust".to_owned();

        let backend = TestBackend::new(100, 1);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal
            .draw(|f| render(f, f.area(), &state, &crate::ui::theme::palette(state.theme)))
            .expect("draw hybrid idle");
        let rendered: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect();
        assert!(!rendered.contains("SELECTED"));
        assert!(!rendered.contains("UNSAVED ORDER"));
        assert!(!rendered.contains("FILTERED"));

        // Global sync error still renders in top bar
        state.sync_status = SyncStatus::Error("network timeout".to_owned());
        terminal
            .draw(|f| render(f, f.area(), &state, &crate::ui::theme::palette(state.theme)))
            .expect("draw error");
        let err_rendered: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect();
        assert!(err_rendered.contains("Error: network timeout"));

        // Narrow 80-col terminal renders without panic
        let narrow_backend = TestBackend::new(80, 1);
        let mut narrow_term = Terminal::new(narrow_backend).expect("narrow backend");
        narrow_term
            .draw(|f| render(f, f.area(), &state, &crate::ui::theme::palette(state.theme)))
            .expect("draw narrow");
    }

    #[test]
    fn header_returns_to_idle_ready_after_toast_ttl_expires() {
        let mut state = AppState {
            viewer_login: Some("octocat".to_owned()),
            rate_limit: Some(sample_rl(4900, 5000)),
            toast: Some(Toast::info("Order: GitHub Order (reversed)")),
            ..Default::default()
        };
        let backend = TestBackend::new(100, 1);
        let mut terminal = Terminal::new(backend).expect("test backend");

        terminal
            .draw(|f| render(f, f.area(), &state, &crate::ui::theme::palette(state.theme)))
            .expect("draw toast");
        let with_toast: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect();
        assert!(with_toast.contains("Order: GitHub Order (reversed)"));

        for _ in 0..crate::app::state::DEFAULT_TOAST_TTL_TICKS {
            let _ = crate::app::update(&mut state, crate::app::Action::Tick);
        }
        assert!(state.toast.is_none());

        terminal
            .draw(|f| render(f, f.area(), &state, &crate::ui::theme::palette(state.theme)))
            .expect("draw idle ready");
        let idle: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect();
        assert!(idle.contains("Ready"));
        assert!(!idle.contains("Order: GitHub Order (reversed)"));
    }
}

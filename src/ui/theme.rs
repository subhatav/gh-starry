use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, BorderType, Borders};

use crate::domain::{ThemeFamily, ThemeId, ThemeVariant};

/// Centralized semantic color tokens for a concrete theme palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemePalette {
    // Surfaces & canvas
    pub surface: Color,
    pub surface_elevated: Color,
    pub surface_subtle: Color,

    // Typography
    pub text_primary: Color,
    pub text_muted: Color,
    pub text_on_accent: Color,

    // Borders & chrome
    pub border_focused: Color,
    pub border_unfocused: Color,
    pub modal_border: Color,

    // Selection & navigation
    pub accent: Color,
    pub highlight_focused_bg: Color,
    pub highlight_focused_fg: Color,
    pub highlight_unfocused_bg: Color,
    pub highlight_unfocused_fg: Color,
    pub key_hint: Color,

    // Semantic status
    pub info: Color,
    pub success: Color,
    pub warning: Color,
    pub error: Color,

    // Badges & pills
    pub badge_stars_bg: Color,
    pub badge_stars_fg: Color,
    pub badge_language_bg: Color,
    pub badge_language_fg: Color,
    pub badge_topic_bg: Color,
    pub badge_topic_fg: Color,
    pub badge_list_bg: Color,
    pub badge_list_fg: Color,
    pub selection_pill_bg: Color,
    pub selection_pill_fg: Color,
    pub unsaved_pill_bg: Color,
    pub unsaved_pill_fg: Color,

    // Future interactive & animation states
    pub hover_bg: Color,
    pub hover_fg: Color,
    pub active_press_bg: Color,
    pub active_press_fg: Color,
    pub animation_accent: Color,
}

const GITHUB_DARK: ThemePalette = ThemePalette {
    surface: Color::Rgb(13, 17, 23),
    surface_elevated: Color::Rgb(22, 27, 34),
    surface_subtle: Color::Rgb(33, 38, 45),
    text_primary: Color::Rgb(230, 237, 243),
    text_muted: Color::Rgb(139, 148, 158),
    text_on_accent: Color::Rgb(13, 17, 23),
    border_focused: Color::Rgb(88, 166, 255),
    border_unfocused: Color::Rgb(48, 54, 61),
    modal_border: Color::Rgb(88, 166, 255),
    accent: Color::Rgb(88, 166, 255),
    highlight_focused_bg: Color::Rgb(88, 166, 255),
    highlight_focused_fg: Color::Rgb(13, 17, 23),
    highlight_unfocused_bg: Color::Rgb(33, 38, 45),
    highlight_unfocused_fg: Color::Rgb(230, 237, 243),
    key_hint: Color::Rgb(121, 192, 255),
    info: Color::Rgb(88, 166, 255),
    success: Color::Rgb(63, 185, 80),
    warning: Color::Rgb(210, 153, 34),
    error: Color::Rgb(248, 81, 73),
    badge_stars_bg: Color::Rgb(210, 153, 34),
    badge_stars_fg: Color::Rgb(13, 17, 23),
    badge_language_bg: Color::Rgb(31, 111, 235),
    badge_language_fg: Color::Rgb(255, 255, 255),
    badge_topic_bg: Color::Rgb(33, 38, 45),
    badge_topic_fg: Color::Rgb(121, 192, 255),
    badge_list_bg: Color::Rgb(137, 87, 229),
    badge_list_fg: Color::Rgb(255, 255, 255),
    selection_pill_bg: Color::Rgb(88, 166, 255),
    selection_pill_fg: Color::Rgb(13, 17, 23),
    unsaved_pill_bg: Color::Rgb(210, 153, 34),
    unsaved_pill_fg: Color::Rgb(13, 17, 23),
    hover_bg: Color::Rgb(28, 33, 40),
    hover_fg: Color::Rgb(230, 237, 243),
    active_press_bg: Color::Rgb(56, 139, 253),
    active_press_fg: Color::Rgb(255, 255, 255),
    animation_accent: Color::Rgb(165, 214, 255),
};

const GITHUB_LIGHT: ThemePalette = ThemePalette {
    surface: Color::Rgb(255, 255, 255),
    surface_elevated: Color::Rgb(246, 248, 250),
    surface_subtle: Color::Rgb(234, 238, 242),
    text_primary: Color::Rgb(31, 35, 40),
    text_muted: Color::Rgb(101, 109, 118),
    text_on_accent: Color::Rgb(255, 255, 255),
    border_focused: Color::Rgb(9, 105, 218),
    border_unfocused: Color::Rgb(208, 215, 222),
    modal_border: Color::Rgb(9, 105, 218),
    accent: Color::Rgb(9, 105, 218),
    highlight_focused_bg: Color::Rgb(9, 105, 218),
    highlight_focused_fg: Color::Rgb(255, 255, 255),
    highlight_unfocused_bg: Color::Rgb(234, 238, 242),
    highlight_unfocused_fg: Color::Rgb(31, 35, 40),
    key_hint: Color::Rgb(9, 105, 218),
    info: Color::Rgb(9, 105, 218),
    success: Color::Rgb(26, 127, 55),
    warning: Color::Rgb(154, 103, 0),
    error: Color::Rgb(207, 34, 46),
    badge_stars_bg: Color::Rgb(191, 135, 0),
    badge_stars_fg: Color::Rgb(255, 255, 255),
    badge_language_bg: Color::Rgb(9, 105, 218),
    badge_language_fg: Color::Rgb(255, 255, 255),
    badge_topic_bg: Color::Rgb(221, 244, 255),
    badge_topic_fg: Color::Rgb(9, 105, 218),
    badge_list_bg: Color::Rgb(130, 80, 223),
    badge_list_fg: Color::Rgb(255, 255, 255),
    selection_pill_bg: Color::Rgb(9, 105, 218),
    selection_pill_fg: Color::Rgb(255, 255, 255),
    unsaved_pill_bg: Color::Rgb(191, 135, 0),
    unsaved_pill_fg: Color::Rgb(255, 255, 255),
    hover_bg: Color::Rgb(243, 244, 246),
    hover_fg: Color::Rgb(31, 35, 40),
    active_press_bg: Color::Rgb(5, 80, 174),
    active_press_fg: Color::Rgb(255, 255, 255),
    animation_accent: Color::Rgb(33, 139, 255),
};

const GRUVBOX_DARK: ThemePalette = ThemePalette {
    surface: Color::Rgb(40, 40, 40),
    surface_elevated: Color::Rgb(60, 56, 54),
    surface_subtle: Color::Rgb(50, 48, 47),
    text_primary: Color::Rgb(235, 219, 178),
    text_muted: Color::Rgb(168, 153, 132),
    text_on_accent: Color::Rgb(40, 40, 40),
    border_focused: Color::Rgb(250, 189, 47),
    border_unfocused: Color::Rgb(102, 92, 84),
    modal_border: Color::Rgb(250, 189, 47),
    accent: Color::Rgb(250, 189, 47),
    highlight_focused_bg: Color::Rgb(250, 189, 47),
    highlight_focused_fg: Color::Rgb(40, 40, 40),
    highlight_unfocused_bg: Color::Rgb(80, 73, 69),
    highlight_unfocused_fg: Color::Rgb(235, 219, 178),
    key_hint: Color::Rgb(131, 165, 152),
    info: Color::Rgb(131, 165, 152),
    success: Color::Rgb(184, 187, 38),
    warning: Color::Rgb(254, 128, 25),
    error: Color::Rgb(251, 73, 52),
    badge_stars_bg: Color::Rgb(250, 189, 47),
    badge_stars_fg: Color::Rgb(40, 40, 40),
    badge_language_bg: Color::Rgb(69, 133, 136),
    badge_language_fg: Color::Rgb(251, 241, 199),
    badge_topic_bg: Color::Rgb(60, 56, 54),
    badge_topic_fg: Color::Rgb(131, 165, 152),
    badge_list_bg: Color::Rgb(177, 98, 134),
    badge_list_fg: Color::Rgb(251, 241, 199),
    selection_pill_bg: Color::Rgb(131, 165, 152),
    selection_pill_fg: Color::Rgb(40, 40, 40),
    unsaved_pill_bg: Color::Rgb(254, 128, 25),
    unsaved_pill_fg: Color::Rgb(40, 40, 40),
    hover_bg: Color::Rgb(60, 56, 54),
    hover_fg: Color::Rgb(235, 219, 178),
    active_press_bg: Color::Rgb(215, 153, 33),
    active_press_fg: Color::Rgb(40, 40, 40),
    animation_accent: Color::Rgb(142, 192, 124),
};

const GRUVBOX_LIGHT: ThemePalette = ThemePalette {
    surface: Color::Rgb(251, 241, 199),
    surface_elevated: Color::Rgb(242, 229, 188),
    surface_subtle: Color::Rgb(235, 219, 178),
    text_primary: Color::Rgb(60, 56, 54),
    text_muted: Color::Rgb(124, 111, 100),
    text_on_accent: Color::Rgb(251, 241, 199),
    border_focused: Color::Rgb(7, 102, 120),
    border_unfocused: Color::Rgb(189, 174, 147),
    modal_border: Color::Rgb(7, 102, 120),
    accent: Color::Rgb(7, 102, 120),
    highlight_focused_bg: Color::Rgb(7, 102, 120),
    highlight_focused_fg: Color::Rgb(251, 241, 199),
    highlight_unfocused_bg: Color::Rgb(213, 196, 161),
    highlight_unfocused_fg: Color::Rgb(60, 56, 54),
    key_hint: Color::Rgb(175, 58, 3),
    info: Color::Rgb(7, 102, 120),
    success: Color::Rgb(121, 116, 14),
    warning: Color::Rgb(181, 118, 20),
    error: Color::Rgb(157, 0, 6),
    badge_stars_bg: Color::Rgb(181, 118, 20),
    badge_stars_fg: Color::Rgb(251, 241, 199),
    badge_language_bg: Color::Rgb(7, 102, 120),
    badge_language_fg: Color::Rgb(251, 241, 199),
    badge_topic_bg: Color::Rgb(235, 219, 178),
    badge_topic_fg: Color::Rgb(7, 102, 120),
    badge_list_bg: Color::Rgb(143, 63, 113),
    badge_list_fg: Color::Rgb(251, 241, 199),
    selection_pill_bg: Color::Rgb(7, 102, 120),
    selection_pill_fg: Color::Rgb(251, 241, 199),
    unsaved_pill_bg: Color::Rgb(181, 118, 20),
    unsaved_pill_fg: Color::Rgb(251, 241, 199),
    hover_bg: Color::Rgb(235, 219, 178),
    hover_fg: Color::Rgb(60, 56, 54),
    active_press_bg: Color::Rgb(66, 123, 88),
    active_press_fg: Color::Rgb(251, 241, 199),
    animation_accent: Color::Rgb(175, 58, 3),
};

/// Resolves a `ThemeId` to its compile-time constant `ThemePalette`.
#[must_use]
pub const fn palette(id: ThemeId) -> ThemePalette {
    match (id.family, id.variant) {
        (ThemeFamily::GitHub, ThemeVariant::Dark) => GITHUB_DARK,
        (ThemeFamily::GitHub, ThemeVariant::Light) => GITHUB_LIGHT,
        (ThemeFamily::Gruvbox, ThemeVariant::Dark) => GRUVBOX_DARK,
        (ThemeFamily::Gruvbox, ThemeVariant::Light) => GRUVBOX_LIGHT,
    }
}

impl ThemePalette {
    /// Base canvas style (primary text on primary surface).
    #[must_use]
    pub const fn surface_style(&self) -> Style {
        Style::new().bg(self.surface).fg(self.text_primary)
    }

    /// Elevated modal surface style.
    #[must_use]
    pub const fn surface_elevated_style(&self) -> Style {
        Style::new().bg(self.surface_elevated).fg(self.text_primary)
    }

    /// Subtle secondary surface style (e.g., ribbon or inactive header background).
    #[must_use]
    pub const fn surface_subtle_style(&self) -> Style {
        Style::new().bg(self.surface_subtle).fg(self.text_primary)
    }

    /// Builds a rounded-border block with focus-aware styling on the primary surface.
    #[must_use]
    pub fn rounded_block<'a>(&self, title: &'a str, focused: bool) -> Block<'a> {
        let border_style = if focused {
            self.border_focused()
        } else {
            self.border_unfocused()
        };
        let title_style = if focused {
            self.border_focused().add_modifier(Modifier::BOLD)
        } else {
            Style::new().fg(self.text_muted)
        };
        Block::default()
            .title(title)
            .title_style(title_style)
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(border_style)
            .style(self.surface_style())
    }

    /// Builds a rounded-border block for elevated modals.
    #[must_use]
    pub fn modal_block<'a>(&self, title: &'a str) -> Block<'a> {
        Block::default()
            .title(title)
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(self.modal_border())
            .style(self.surface_elevated_style())
    }

    /// Top header bar title style.
    #[must_use]
    pub fn header_title(&self) -> Style {
        Style::default()
            .fg(self.accent)
            .add_modifier(Modifier::BOLD)
    }

    /// Top header bar username style.
    #[must_use]
    pub fn header_user(&self) -> Style {
        Style::default().fg(self.text_primary)
    }

    /// Focused pane border style.
    #[must_use]
    pub fn border_focused(&self) -> Style {
        Style::default().fg(self.border_focused)
    }

    /// Unfocused pane border style.
    #[must_use]
    pub fn border_unfocused(&self) -> Style {
        Style::default().fg(self.border_unfocused)
    }

    /// Selected row highlight style when the pane is focused.
    #[must_use]
    pub fn highlight_focused(&self) -> Style {
        Style::default()
            .bg(self.highlight_focused_bg)
            .fg(self.highlight_focused_fg)
            .add_modifier(Modifier::BOLD)
    }

    /// Selected row highlight style when the pane is unfocused.
    #[must_use]
    pub fn highlight_unfocused(&self) -> Style {
        Style::default()
            .bg(self.highlight_unfocused_bg)
            .fg(self.highlight_unfocused_fg)
            .add_modifier(Modifier::BOLD)
    }

    /// Muted secondary metadata style.
    #[must_use]
    pub fn muted(&self) -> Style {
        Style::default().fg(self.text_muted)
    }

    /// Warning / error status style.
    #[must_use]
    pub fn error_style(&self) -> Style {
        Style::default().fg(self.error).add_modifier(Modifier::BOLD)
    }

    /// Success toast style.
    #[must_use]
    pub fn success_style(&self) -> Style {
        Style::default()
            .fg(self.success)
            .add_modifier(Modifier::BOLD)
    }

    /// Info / loading indicator style.
    #[must_use]
    pub fn loading_style(&self) -> Style {
        Style::default()
            .fg(self.warning)
            .add_modifier(Modifier::BOLD)
    }

    /// Keybinding hint style.
    #[must_use]
    pub fn key_hint(&self) -> Style {
        Style::default().fg(self.key_hint)
    }

    /// Modal border style.
    #[must_use]
    pub fn modal_border(&self) -> Style {
        Style::default()
            .fg(self.modal_border)
            .add_modifier(Modifier::BOLD)
    }

    /// Styled badge for star count in the Repo Detail modal.
    #[must_use]
    pub fn badge_stars(&self) -> Style {
        Style::default()
            .bg(self.badge_stars_bg)
            .fg(self.badge_stars_fg)
            .add_modifier(Modifier::BOLD)
    }

    /// Styled badge for primary programming language in the Repo Detail modal.
    #[must_use]
    pub fn badge_language(&self) -> Style {
        Style::default()
            .bg(self.badge_language_bg)
            .fg(self.badge_language_fg)
            .add_modifier(Modifier::BOLD)
    }

    /// Styled badge for repository topics in the Repo Detail modal.
    #[must_use]
    pub fn badge_topic(&self) -> Style {
        Style::default()
            .bg(self.badge_topic_bg)
            .fg(self.badge_topic_fg)
    }

    /// Styled badge for Star List memberships in the Repo Detail modal.
    #[must_use]
    pub fn badge_list(&self) -> Style {
        Style::default()
            .bg(self.badge_list_bg)
            .fg(self.badge_list_fg)
            .add_modifier(Modifier::BOLD)
    }

    /// Section heading style inside modals.
    #[must_use]
    pub fn section_label(&self) -> Style {
        Style::default()
            .fg(self.text_primary)
            .add_modifier(Modifier::BOLD)
    }

    /// Highlighted bottom ribbon style for Selection Mode.
    #[must_use]
    pub fn selection_ribbon(&self) -> Style {
        Style::default()
            .bg(self.selection_pill_bg)
            .fg(self.selection_pill_fg)
            .add_modifier(Modifier::BOLD)
    }

    /// Highlighted bottom ribbon style for Unsaved Order actions.
    #[must_use]
    pub fn unsaved_ribbon_hint(&self) -> Style {
        Style::default()
            .fg(self.warning)
            .add_modifier(Modifier::BOLD)
    }

    /// High-contrast Top Header Bar pill style for Selection Mode (`● N SELECTED`).
    #[must_use]
    pub fn selection_badge(&self) -> Style {
        Style::default()
            .bg(self.selection_pill_bg)
            .fg(self.selection_pill_fg)
            .add_modifier(Modifier::BOLD)
    }

    /// High-contrast Top Header Bar pill style for Unsaved Order Mode (`● UNSAVED ORDER`).
    #[must_use]
    pub fn unsaved_badge(&self) -> Style {
        Style::default()
            .bg(self.unsaved_pill_bg)
            .fg(self.unsaved_pill_fg)
            .add_modifier(Modifier::BOLD)
    }

    /// Future-ready pointer/hover highlight style.
    #[must_use]
    pub fn hover_style(&self) -> Style {
        Style::default().bg(self.hover_bg).fg(self.hover_fg)
    }

    /// Future-ready active/pressed interactive style.
    #[must_use]
    pub fn active_press_style(&self) -> Style {
        Style::default()
            .bg(self.active_press_bg)
            .fg(self.active_press_fg)
            .add_modifier(Modifier::BOLD)
    }

    /// Future-ready subtle animation/progress accent style.
    #[must_use]
    pub fn animation_accent_style(&self) -> Style {
        Style::default().fg(self.animation_accent)
    }

    /// Semantic modal footer key-hint style for primary confirm actions (`[Enter]`, `[y]`).
    #[must_use]
    pub fn key_hint_primary_style(&self) -> Style {
        Style::default()
            .fg(self.success)
            .add_modifier(Modifier::BOLD)
    }

    /// Semantic modal footer key-hint style for destructive actions (`[Enter]` Delete, `[q]` Force Quit).
    #[must_use]
    pub fn key_hint_destructive_style(&self) -> Style {
        Style::default().fg(self.error).add_modifier(Modifier::BOLD)
    }

    /// Semantic modal footer key-hint style for cancel/dismiss actions (`[Esc]`, `[n]`).
    #[must_use]
    pub fn key_hint_cancel_style(&self) -> Style {
        Style::default()
            .fg(self.text_muted)
            .add_modifier(Modifier::BOLD)
    }

    /// Semantic modal footer key-hint style for navigation/toggle keys (`[j/k]`, `[Tab]`, `[Space]`).
    #[must_use]
    pub fn key_hint_nav_style(&self) -> Style {
        Style::default().fg(self.info)
    }
}

/// Returns the platform-appropriate reorder key token for the Bottom Ribbon.
#[must_use]
pub const fn format_reorder_ribbon_key(is_macos: bool) -> &'static str {
    if is_macos {
        "[Opt+↑/↓]"
    } else {
        "[Alt+↑/↓]"
    }
}

/// Returns the reorder key token for the current compile target.
#[must_use]
pub const fn reorder_ribbon_key() -> &'static str {
    format_reorder_ribbon_key(cfg!(target_os = "macos"))
}

/// Returns the platform-appropriate reorder keybinding label for the Help modal.
#[must_use]
pub const fn format_reorder_help_keys(is_macos: bool) -> &'static str {
    if is_macos {
        "Opt+Up / Opt+Dn"
    } else {
        "Alt+Up / Alt+Dn"
    }
}

/// Returns the reorder Help modal keybinding label for the current compile target.
#[must_use]
pub const fn reorder_help_keys() -> &'static str {
    format_reorder_help_keys(cfg!(target_os = "macos"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_reorder_hints_use_opt_on_macos_and_alt_elsewhere() {
        assert_eq!(format_reorder_ribbon_key(true), "[Opt+↑/↓]");
        assert_eq!(format_reorder_ribbon_key(false), "[Alt+↑/↓]");
        assert_eq!(format_reorder_help_keys(true), "Opt+Up / Opt+Dn");
        assert_eq!(format_reorder_help_keys(false), "Alt+Up / Alt+Dn");
    }

    #[test]
    fn all_six_palettes_have_distinct_foreground_and_surface_separation() {
        for id in ThemeId::ALL {
            let p = palette(id);
            assert_ne!(p.surface, p.text_primary, "{id:?} surface == text_primary");
            assert_ne!(p.surface, p.text_muted, "{id:?} surface == text_muted");
            assert_ne!(
                p.highlight_focused_bg, p.highlight_focused_fg,
                "{id:?} focused highlight bg == fg"
            );
            assert_ne!(
                p.highlight_unfocused_bg, p.highlight_unfocused_fg,
                "{id:?} unfocused highlight bg == fg"
            );
            assert_ne!(p.hover_bg, p.hover_fg, "{id:?} hover bg == fg");
            assert_ne!(
                p.active_press_bg, p.active_press_fg,
                "{id:?} active_press bg == fg"
            );
            // Verify future-ready helper methods resolve cleanly.
            assert_eq!(p.hover_style().fg, Some(p.hover_fg));
            assert_eq!(p.active_press_style().fg, Some(p.active_press_fg));
            assert_eq!(p.animation_accent_style().fg, Some(p.animation_accent));
        }
    }

    #[test]
    fn dark_and_light_variants_differ_for_every_family() {
        for family in ThemeFamily::ALL {
            let dark = palette(ThemeId::new(family, ThemeVariant::Dark));
            let light = palette(ThemeId::new(family, ThemeVariant::Light));
            assert_ne!(
                dark.surface, light.surface,
                "{family:?} dark == light surface"
            );
            assert_ne!(
                dark.text_primary, light.text_primary,
                "{family:?} dark == light text_primary"
            );
        }
    }

    #[test]
    fn full_ui_renders_cleanly_for_all_four_palettes_and_theme_picker_modal() {
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;

        use crate::app::{AppState, ModalState};

        for id in ThemeId::ALL {
            let mut state = AppState::new();
            state.theme = id;
            state.modal = ModalState::ThemePicker {
                previous: ThemeId::default(),
                cursor_family: id.family,
                cursor_variant: id.variant,
            };

            let backend = TestBackend::new(100, 30);
            let mut terminal = Terminal::new(backend).expect("test backend");
            terminal
                .draw(|f| crate::ui::render(f, &state))
                .expect("draw");
            let buf = terminal.backend().buffer();
            let text: String = buf
                .content()
                .iter()
                .map(ratatui::buffer::Cell::symbol)
                .collect();
            assert!(
                text.contains("Theme Picker"),
                "expected Theme Picker modal for {id:?}"
            );
            assert!(
                text.contains(id.display_name()),
                "expected active theme name {} for {id:?}",
                id.display_name()
            );
        }
    }
}

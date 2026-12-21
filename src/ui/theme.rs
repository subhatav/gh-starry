use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, BorderType, Borders};

/// Builds a rounded-border block with focus-aware styling.
#[must_use]
pub fn rounded_block(title: &str, focused: bool) -> Block<'_> {
    let border_style = if focused {
        border_focused()
    } else {
        border_unfocused()
    };
    Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(border_style)
}

/// Top header bar title style.
#[must_use]
pub fn header_title() -> Style {
    Style::default()
        .fg(Color::Cyan)
        .add_modifier(Modifier::BOLD)
}

/// Top header bar username style.
#[must_use]
pub fn header_user() -> Style {
    Style::default().fg(Color::White)
}

/// Focused pane border style.
#[must_use]
pub fn border_focused() -> Style {
    Style::default().fg(Color::Cyan)
}

/// Unfocused pane border style.
#[must_use]
pub fn border_unfocused() -> Style {
    Style::default().fg(Color::DarkGray)
}

/// Selected row highlight style when the pane is focused.
#[must_use]
pub fn highlight_focused() -> Style {
    Style::default()
        .bg(Color::Cyan)
        .fg(Color::Black)
        .add_modifier(Modifier::BOLD)
}

/// Selected row highlight style when the pane is unfocused.
#[must_use]
pub fn highlight_unfocused() -> Style {
    Style::default()
        .bg(Color::DarkGray)
        .fg(Color::White)
        .add_modifier(Modifier::BOLD)
}

/// Muted secondary metadata style.
#[must_use]
pub fn muted() -> Style {
    Style::default().fg(Color::DarkGray)
}

/// Warning / error status style.
#[must_use]
pub fn error_style() -> Style {
    Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
}

/// Success toast style.
#[must_use]
pub fn success_style() -> Style {
    Style::default()
        .fg(Color::Green)
        .add_modifier(Modifier::BOLD)
}

/// Info / loading indicator style.
#[must_use]
pub fn loading_style() -> Style {
    Style::default()
        .fg(Color::Yellow)
        .add_modifier(Modifier::BOLD)
}

/// Keybinding hint style.
#[must_use]
pub fn key_hint() -> Style {
    Style::default().fg(Color::Cyan)
}

/// Modal border style.
#[must_use]
pub fn modal_border() -> Style {
    Style::default()
        .fg(Color::Cyan)
        .add_modifier(Modifier::BOLD)
}

/// Styled badge for star count in the Repo Detail modal.
#[must_use]
pub fn badge_stars() -> Style {
    Style::default()
        .bg(Color::Yellow)
        .fg(Color::Black)
        .add_modifier(Modifier::BOLD)
}

/// Styled badge for primary programming language in the Repo Detail modal.
#[must_use]
pub fn badge_language() -> Style {
    Style::default()
        .bg(Color::Blue)
        .fg(Color::White)
        .add_modifier(Modifier::BOLD)
}

/// Styled badge for repository topics in the Repo Detail modal.
#[must_use]
pub fn badge_topic() -> Style {
    Style::default().bg(Color::DarkGray).fg(Color::Cyan)
}

/// Styled badge for Star List memberships in the Repo Detail modal.
#[must_use]
pub fn badge_list() -> Style {
    Style::default()
        .bg(Color::Magenta)
        .fg(Color::White)
        .add_modifier(Modifier::BOLD)
}

/// Section heading style inside modals.
#[must_use]
pub fn section_label() -> Style {
    Style::default()
        .fg(Color::White)
        .add_modifier(Modifier::BOLD)
}

/// Highlighted bottom ribbon style for Selection Mode.
#[must_use]
pub fn selection_ribbon() -> Style {
    Style::default()
        .bg(Color::Cyan)
        .fg(Color::Black)
        .add_modifier(Modifier::BOLD)
}

/// Highlighted bottom ribbon style for Unsaved Order actions.
#[must_use]
pub fn unsaved_ribbon_hint() -> Style {
    Style::default()
        .fg(Color::Yellow)
        .add_modifier(Modifier::BOLD)
}

/// High-contrast Top Header Bar pill style for Selection Mode (`● N SELECTED`).
#[must_use]
pub fn selection_badge() -> Style {
    Style::default()
        .bg(Color::Cyan)
        .fg(Color::Black)
        .add_modifier(Modifier::BOLD)
}

/// High-contrast Top Header Bar pill style for Unsaved Order Mode (`● UNSAVED ORDER`).
#[must_use]
pub fn unsaved_badge() -> Style {
    Style::default()
        .bg(Color::Yellow)
        .fg(Color::Black)
        .add_modifier(Modifier::BOLD)
}

/// Returns the platform-appropriate reorder keybinding hint for the Bottom Ribbon.
#[must_use]
pub const fn format_reorder_ribbon_hint(is_macos: bool) -> &'static str {
    if is_macos {
        "[Opt+↑/↓] "
    } else {
        "[Alt+↑/↓] "
    }
}

/// Returns the reorder keybinding hint for the current compile target.
#[must_use]
pub const fn reorder_ribbon_hint() -> &'static str {
    format_reorder_ribbon_hint(cfg!(target_os = "macos"))
}

/// Returns the platform-appropriate reorder keybinding line for the Help modal.
#[must_use]
pub const fn format_reorder_help_hint(is_macos: bool) -> &'static str {
    if is_macos {
        "  Opt+Up / Opt+Dn Move repo up / down (staged)"
    } else {
        "  Alt+Up / Alt+Dn Move repo up / down (staged)"
    }
}

/// Returns the reorder Help modal line for the current compile target.
#[must_use]
pub const fn reorder_help_hint() -> &'static str {
    format_reorder_help_hint(cfg!(target_os = "macos"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_reorder_hints_use_opt_on_macos_and_alt_elsewhere() {
        assert_eq!(format_reorder_ribbon_hint(true), "[Opt+↑/↓] ");
        assert_eq!(format_reorder_ribbon_hint(false), "[Alt+↑/↓] ");
        assert!(format_reorder_help_hint(true).contains("Opt+Up / Opt+Dn"));
        assert!(!format_reorder_help_hint(true).contains("Alt+"));
        assert!(format_reorder_help_hint(false).contains("Alt+Up / Alt+Dn"));
    }
}

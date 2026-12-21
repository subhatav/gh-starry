use ratatui::style::{Color, Modifier, Style};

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

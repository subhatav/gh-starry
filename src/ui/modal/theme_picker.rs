use ratatui::Frame;
use ratatui::style::Style;
use ratatui::text::{Line, Span};

use super::render_paragraph_modal;
use crate::domain::{ThemeFamily, ThemeId, ThemeVariant};
use crate::ui::theme::{self, ThemePalette};

/// Renders the 2D Theme Picker modal (`GitHub`, `GruvBox` × `Dark`/`Light`)
/// with live color swatches and keybinding hints.
pub(super) fn render_theme_picker(
    frame: &mut Frame,
    cursor_family: ThemeFamily,
    cursor_variant: ThemeVariant,
    palette: &ThemePalette,
) {
    let active_id = ThemeId::new(cursor_family, cursor_variant);
    let mut lines = vec![
        Line::from(vec![
            Span::styled("Active preview: ", palette.muted()),
            Span::styled(active_id.display_name(), palette.header_title()),
        ]),
        Line::from(""),
    ];

    for family in ThemeFamily::ALL {
        let is_row = family == cursor_family;
        let prefix = if is_row { "▸ " } else { "  " };
        let family_label = format!("{:<9}", family.label());

        let dark_p = theme::palette(ThemeId::new(family, ThemeVariant::Dark));
        let light_p = theme::palette(ThemeId::new(family, ThemeVariant::Light));

        let dark_selected = is_row && cursor_variant == ThemeVariant::Dark;
        let light_selected = is_row && cursor_variant == ThemeVariant::Light;

        let dark_style = if dark_selected {
            palette.highlight_focused()
        } else {
            palette.muted()
        };
        let light_style = if light_selected {
            palette.highlight_focused()
        } else {
            palette.muted()
        };

        let mut spans = vec![
            Span::styled(
                prefix,
                if is_row {
                    palette.header_title()
                } else {
                    palette.muted()
                },
            ),
            Span::styled(
                family_label,
                if is_row {
                    palette.section_label()
                } else {
                    Style::default()
                },
            ),
            Span::raw(" "),
            Span::styled(" Dark ", dark_style),
            Span::raw(" "),
            Span::styled("■", Style::new().fg(dark_p.surface)),
            Span::styled("■", Style::new().fg(dark_p.accent)),
            Span::styled("■", Style::new().fg(dark_p.success)),
            Span::raw("   "),
            Span::styled(" Light ", light_style),
            Span::raw(" "),
            Span::styled("■", Style::new().fg(light_p.surface)),
            Span::styled("■", Style::new().fg(light_p.accent)),
            Span::styled("■", Style::new().fg(light_p.success)),
        ];
        if is_row {
            spans.push(Span::raw(" "));
        }
        lines.push(Line::from(spans));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("[↑/↓ j/k] ", palette.key_hint()),
        Span::raw("Theme  "),
        Span::styled("[←/→ h/l] ", palette.key_hint()),
        Span::raw("Dark/Light"),
    ]));
    lines.push(Line::from(vec![
        Span::styled("[Enter] ", palette.success_style()),
        Span::raw("Apply  "),
        Span::styled("[Esc] ", palette.key_hint()),
        Span::raw("Revert"),
    ]));

    render_paragraph_modal(
        frame,
        " Theme Picker ",
        lines,
        palette.modal_border(),
        palette,
    );
}

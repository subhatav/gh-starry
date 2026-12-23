use ratatui::Frame;
use ratatui::text::{Line, Span};

use super::{ModalKeyHint, render_scrollable_modal_with_hints};
use crate::ui::theme::{self, ThemePalette};

struct HelpEntry {
    keys: &'static str,
    description: &'static str,
}

struct HelpSection {
    title: &'static str,
    entries: &'static [HelpEntry],
}

const HELP_SECTIONS: &[HelpSection] = &[
    HelpSection {
        title: "Navigation",
        entries: &[
            HelpEntry {
                keys: "j/k, Up/Down",
                description: "Move selection up / down",
            },
            HelpEntry {
                keys: "PgUp/Dn, ^u/^d",
                description: "Jump one visible page",
            },
            HelpEntry {
                keys: "Tab, h/l",
                description: "Switch focus (Lists / Repos)",
            },
            HelpEntry {
                keys: "[ / ]",
                description: "Shrink / widen sidebar split",
            },
            HelpEntry {
                keys: "{ / }",
                description: "Shrink / grow bottom Details pane",
            },
            HelpEntry {
                keys: "|",
                description: "Reset layout to defaults",
            },
            HelpEntry {
                keys: "Enter / i",
                description: "Open Details modal",
            },
            HelpEntry {
                keys: "/  |  Esc",
                description: "Fuzzy filter  |  Clear filter / selection",
            },
        ],
    },
    HelpSection {
        title: "Mouse",
        entries: &[
            HelpEntry {
                keys: "Click / Wheel",
                description: "Focus & select rows, scroll panes/modals",
            },
            HelpEntry {
                keys: "Shift/Opt + Drag",
                description: "Native terminal text selection",
            },
        ],
    },
    HelpSection {
        title: "Star Lists",
        entries: &[
            HelpEntry {
                keys: "n / c / d",
                description: "Create / Edit / Delete list (Lists pane)",
            },
            HelpEntry {
                keys: "Space / m",
                description: "Multi-select repos / Manage Lists modal",
            },
        ],
    },
    HelpSection {
        title: "Sorting & Order",
        entries: &[
            HelpEntry {
                keys: "s / v",
                description: "Sort Picker / Reverse order (staged)",
            },
            HelpEntry {
                keys: theme::reorder_help_keys(),
                description: "Move repo up / down (staged)",
            },
            HelpEntry {
                keys: "z / p",
                description: "Reset order / Push order to GitHub",
            },
        ],
    },
    HelpSection {
        title: "Utilities",
        entries: &[
            HelpEntry {
                keys: "a / t",
                description: "Switch Account / Theme Picker",
            },
            HelpEntry {
                keys: "e / o / r",
                description: "Export / Open in browser / Sync",
            },
            HelpEntry {
                keys: "? / q",
                description: "Help / Quit (Ctrl+C force-quits)",
            },
        ],
    },
];

pub(super) fn build_help_lines(palette: &ThemePalette) -> Vec<Line<'static>> {
    const INDENT: &str = "  ";
    const GUTTER: usize = 2;

    let max_key_width = HELP_SECTIONS
        .iter()
        .flat_map(|section| section.entries.iter())
        .map(|entry| Span::raw(entry.keys).width())
        .max()
        .unwrap_or(0);

    let max_row_width = HELP_SECTIONS
        .iter()
        .flat_map(|section| section.entries.iter())
        .map(|entry| INDENT.len() + max_key_width + GUTTER + Span::raw(entry.description).width())
        .max()
        .unwrap_or(48);

    let mut lines = Vec::new();
    for (idx, section) in HELP_SECTIONS.iter().enumerate() {
        if idx > 0 {
            lines.push(Line::from(""));
        }
        let header_prefix = format!("▸ {} ", section.title);
        let rule_len = max_row_width.saturating_sub(header_prefix.chars().count());
        lines.push(Line::from(vec![
            Span::styled(header_prefix, palette.section_label()),
            Span::styled("─".repeat(rule_len), palette.muted()),
        ]));
        for entry in section.entries {
            let key_width = Span::raw(entry.keys).width();
            let pad = max_key_width.saturating_sub(key_width) + GUTTER;
            lines.push(Line::from(vec![
                Span::raw(INDENT),
                Span::styled(entry.keys, palette.key_hint()),
                Span::raw(" ".repeat(pad)),
                Span::raw(entry.description),
            ]));
        }
    }
    lines
}

pub(super) fn render_help_modal(frame: &mut Frame, scroll: u16, palette: &ThemePalette) {
    let lines = build_help_lines(palette);
    let hints = [
        ModalKeyHint::nav("j/k", "Scroll"),
        ModalKeyHint::cancel("?/Esc/q", "Close"),
    ];
    render_scrollable_modal_with_hints(
        frame,
        " Help — Keybindings ",
        lines,
        scroll,
        &hints,
        palette.modal_border(),
        palette,
    );
}

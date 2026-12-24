use ratatui::Frame;
use ratatui::text::{Line, Span};

use super::{ModalKeyHint, render_scrollable_modal_with_hints};
use crate::ui::theme::{self, ThemePalette};

const INDENT: &str = "  ";
const GUTTER: usize = 2;
const CASE_NOTE: &str = "Single-letter shortcuts are case-insensitive.";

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
                keys: "Enter / i",
                description: "View list / repo details",
            },
            HelpEntry {
                keys: "j/k, ↑/↓",
                description: "Move selection up / down",
            },
            HelpEntry {
                keys: "Tab, h/l, ←/→",
                description: "Switch focus (lists / repos)",
            },
            HelpEntry {
                keys: "PgUp/Dn, ^u/^d",
                description: "Jump one visible page",
            },
            HelpEntry {
                keys: "/ · Esc",
                description: "Fuzzy filter · clear / close",
            },
            HelpEntry {
                keys: "[ / ] · { / } · |",
                description: "Resize: sidebar · details · reset",
            },
        ],
    },
    HelpSection {
        title: "Star Lists",
        entries: &[
            HelpEntry {
                keys: "n / c / d",
                description: "Create / edit / delete list (lists pane)",
            },
            HelpEntry {
                keys: "Space / m",
                description: "Multi-select repos / manage lists modal",
            },
        ],
    },
    HelpSection {
        title: "Sort & Order",
        entries: &[
            HelpEntry {
                keys: "s / v",
                description: "Sort picker / reverse order (staged)",
            },
            HelpEntry {
                keys: theme::reorder_help_keys(),
                description: "Move repo up / down (staged)",
            },
            HelpEntry {
                keys: "z / p",
                description: "Reset order / push order to GitHub",
            },
        ],
    },
    HelpSection {
        title: "Utilities",
        entries: &[
            HelpEntry {
                keys: "e / o / r",
                description: "Export / open in browser / sync",
            },
            HelpEntry {
                keys: "a / t",
                description: "Switch account / theme picker",
            },
            HelpEntry {
                keys: "? / q",
                description: "Help / quit (Ctrl+C force-quits)",
            },
        ],
    },
    HelpSection {
        title: "Mouse",
        entries: &[
            HelpEntry {
                keys: "Click · Wheel",
                description: "Focus & select rows · scrolling",
            },
            HelpEntry {
                keys: "Shift/Opt + Drag",
                description: "Native terminal text selection",
            },
        ],
    },
];

pub(super) fn build_help_lines(palette: &ThemePalette) -> Vec<Line<'static>> {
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

    let mut lines = vec![
        Line::from(Span::styled(CASE_NOTE, palette.muted())),
        Line::from(""),
    ];

    for (idx, section) in HELP_SECTIONS.iter().enumerate() {
        if idx > 0 {
            lines.push(Line::from(""));
        }
        let header_prefix = format!("▸ {} ", section.title);
        let rule_len = max_row_width.saturating_sub(Span::raw(&header_prefix).width());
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

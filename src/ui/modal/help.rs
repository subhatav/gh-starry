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
                description: "Move selection (case-insensitive)",
            },
            HelpEntry {
                keys: "PgUp / PgDn, Ctrl+u / Ctrl+d",
                description: "Jump up / down one visible page",
            },
            HelpEntry {
                keys: "Tab, h/l",
                description: "Switch focus between Lists & Repos",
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
                description: "Reset layout (sidebar & details pane)",
            },
            HelpEntry {
                keys: "Enter / i",
                description: "Open List Details (Lists) or Repo Details (Repos)",
            },
            HelpEntry {
                keys: "/",
                description: "Fuzzy filter (name, desc, topics, lang)",
            },
            HelpEntry {
                keys: "Esc",
                description: "Clear filter or multi-select",
            },
        ],
    },
    HelpSection {
        title: "Organizing Star Lists",
        entries: &[
            HelpEntry {
                keys: "n / c / d",
                description: "Create / Edit / Delete Star List (Lists pane)",
            },
            HelpEntry {
                keys: "Space",
                description: "Toggle multi-select on repos (Repos pane)",
            },
            HelpEntry {
                keys: "m",
                description: "Manage Lists modal (single or batch)",
            },
        ],
    },
    HelpSection {
        title: "Sorting & Pushing Order",
        entries: &[
            HelpEntry {
                keys: "s / v",
                description: "Sort Picker / Reverse list order (staged)",
            },
            HelpEntry {
                keys: theme::reorder_help_keys(),
                description: "Move repo up / down (staged)",
            },
            HelpEntry {
                keys: "z / p",
                description: "Reset order / Push order to GitHub.com",
            },
        ],
    },
    HelpSection {
        title: "Account & Utilities",
        entries: &[
            HelpEntry {
                keys: "a",
                description: "Switch GitHub Account / Token (in-memory)",
            },
            HelpEntry {
                keys: "t",
                description: "Open Theme Picker (GitHub / GruvBox)",
            },
            HelpEntry {
                keys: "e / o / r / ? / q",
                description: "Export / Open browser / Sync / Help / Quit",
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

    let mut lines = Vec::new();
    for (idx, section) in HELP_SECTIONS.iter().enumerate() {
        if idx > 0 {
            lines.push(Line::from(""));
        }
        let rule_len = 36usize.saturating_sub(section.title.chars().count() + 3);
        lines.push(Line::from(vec![
            Span::styled(format!("▸ {} ", section.title), palette.section_label()),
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

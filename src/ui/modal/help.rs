use ratatui::Frame;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap};

use super::{compute_paragraph_modal_dims, lines_wrapped_height};
use crate::ui::theme;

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
                keys: "Enter / i",
                description: "Open List Details (Lists) or Repo Details (Repos)",
            },
            HelpEntry {
                keys: "[/], -/+, 0",
                description: "Resize / reset Repo Details modal width & height",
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
                description: "Reset staged order / Push order to GitHub.com",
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
                keys: "e / o / r / ? / q",
                description: "Export / Open browser / Sync / Help / Quit",
            },
        ],
    },
];

pub(super) fn build_help_lines() -> Vec<Line<'static>> {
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
        lines.push(Line::from(Span::styled(
            section.title,
            theme::modal_border(),
        )));
        for entry in section.entries {
            let key_width = Span::raw(entry.keys).width();
            let pad = max_key_width.saturating_sub(key_width) + GUTTER;
            lines.push(Line::from(vec![
                Span::raw(INDENT),
                Span::styled(entry.keys, theme::key_hint()),
                Span::raw(" ".repeat(pad)),
                Span::raw(entry.description),
            ]));
        }
    }
    lines
}

pub(super) fn render_help_modal(frame: &mut Frame, scroll: u16) {
    let lines = build_help_lines();

    let base_title = " Help (? or Esc to close) ";
    let dims = compute_paragraph_modal_dims(base_title, &lines, frame.area());
    let total_rows = lines_wrapped_height(&lines, dims.inner_width);
    let max_scroll = total_rows.saturating_sub(dims.inner_height);
    let clamped_scroll = scroll.min(max_scroll);

    let title = if dims.scrollable {
        " Help ([j/k] Scroll, Esc to close) "
    } else {
        base_title
    };

    frame.render_widget(Clear, dims.rect);
    let widget = Paragraph::new(lines)
        .wrap(Wrap { trim: true })
        .scroll((clamped_scroll, 0))
        .block(
            Block::default()
                .title(title)
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(theme::modal_border()),
        );
    frame.render_widget(widget, dims.rect);
}

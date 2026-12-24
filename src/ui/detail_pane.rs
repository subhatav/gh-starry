use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};

use crate::app::{AppState, PaneFocus, SidebarEntry, SyncStatus};
use crate::domain::Repository;
use crate::ui::theme::{self, ThemePalette};

/// Pure view-model representing the active bottom keybinding ribbon mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RibbonContext {
    Syncing,
    SelectionAndUnsaved { count: usize },
    SelectionMode { count: usize },
    UnsavedOrder,
    ViewsFocused,
    ListsFocused,
    ReposFocused { in_star_list: bool },
}

impl RibbonContext {
    /// Derives the active bottom ribbon context solely from `AppState`.
    #[must_use]
    pub fn from_state(state: &AppState) -> Self {
        if state.sync_status == SyncStatus::Loading {
            return Self::Syncing;
        }
        let selected_count = state.selected_repo_ids.len();
        let is_dirty = state.active_list_is_dirty();

        if selected_count > 0 && is_dirty {
            return Self::SelectionAndUnsaved {
                count: selected_count,
            };
        }
        if selected_count > 0 {
            return Self::SelectionMode {
                count: selected_count,
            };
        }
        if is_dirty {
            return Self::UnsavedOrder;
        }

        let active_entry = state.active_sidebar_entry();
        match state.focus {
            PaneFocus::Lists => match active_entry {
                SidebarEntry::List(_) => Self::ListsFocused,
                SidebarEntry::AllStars | SidebarEntry::Uncategorized => Self::ViewsFocused,
            },
            PaneFocus::Repos => Self::ReposFocused {
                in_star_list: matches!(active_entry, SidebarEntry::List(_)),
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RibbonStyle {
    Normal,
    Unsaved,
}

#[derive(Debug, Clone, Copy)]
struct RibbonItem {
    key: &'static str,
    label: &'static str,
    style: RibbonStyle,
}

impl RibbonItem {
    const fn new(key: &'static str, label: &'static str) -> Self {
        Self {
            key,
            label,
            style: RibbonStyle::Normal,
        }
    }

    const fn unsaved(key: &'static str, label: &'static str) -> Self {
        Self {
            key,
            label,
            style: RibbonStyle::Unsaved,
        }
    }

    fn key_style(self, palette: &ThemePalette) -> ratatui::style::Style {
        match self.style {
            RibbonStyle::Normal => palette.key_hint(),
            RibbonStyle::Unsaved => palette.unsaved_ribbon_hint(),
        }
    }

    /// Visible display width of `"{key} {label}"`.
    fn display_width(self) -> usize {
        Span::raw(self.key).width() + 1 + Span::raw(self.label).width()
    }
}

const HELP_ITEM: RibbonItem = RibbonItem::new("[?]", "Help");

const SELECTION_AND_UNSAVED_ITEMS: &[RibbonItem] = &[
    RibbonItem::new("[m]", "Assign"),
    RibbonItem::new("[Esc]", "Clear"),
    RibbonItem::unsaved("[p]", "Push"),
    RibbonItem::unsaved("[z]", "Reset"),
    RibbonItem::new("[Enter/i]", "Detail"),
    RibbonItem::new("[o]", "Open"),
];

const SELECTION_MODE_ITEMS: &[RibbonItem] = &[
    RibbonItem::new("[m]", "Assign"),
    RibbonItem::new("[Space]", "Toggle"),
    RibbonItem::new("[Esc]", "Clear"),
    RibbonItem::new("[Enter/i]", "Detail"),
    RibbonItem::new("[o]", "Open"),
    RibbonItem::new("[q]", "Quit"),
];

const UNSAVED_ORDER_ITEMS: &[RibbonItem] = &[
    RibbonItem::unsaved("[p]", "Push"),
    RibbonItem::unsaved("[z]", "Reset"),
    RibbonItem::new(theme::reorder_ribbon_key(), "Reorder"),
    RibbonItem::new("[Enter/i]", "Detail"),
    RibbonItem::new("[s]", "Sort"),
    RibbonItem::new("[v]", "Reverse"),
];

const VIEWS_FOCUSED_ITEMS: &[RibbonItem] = &[
    RibbonItem::new("[j/k]", "Nav"),
    RibbonItem::new("[Tab/Enter]", "Repos"),
    RibbonItem::new("[/]", "Filter"),
    RibbonItem::new("[r]", "Sync"),
    RibbonItem::new("[t]", "Theme"),
    RibbonItem::new("[e]", "Export"),
    RibbonItem::new("[a]", "Account"),
    RibbonItem::new("[q]", "Quit"),
];

const LISTS_FOCUSED_ITEMS: &[RibbonItem] = &[
    RibbonItem::new("[n]", "New"),
    RibbonItem::new("[c]", "Edit"),
    RibbonItem::new("[d]", "Delete"),
    RibbonItem::new("[Tab/Enter]", "Repos"),
    RibbonItem::new("[r]", "Sync"),
    RibbonItem::new("[t]", "Theme"),
    RibbonItem::new("[e]", "Export"),
    RibbonItem::new("[a]", "Account"),
    RibbonItem::new("[q]", "Quit"),
];

const REPOS_IN_LIST_ITEMS: &[RibbonItem] = &[
    RibbonItem::new("[Enter/i]", "Detail"),
    RibbonItem::new("[Space]", "Select"),
    RibbonItem::new("[m]", "Lists"),
    RibbonItem::new(theme::reorder_ribbon_key(), "Reorder"),
    RibbonItem::new("[s]", "Sort"),
    RibbonItem::new("[v]", "Reverse"),
    RibbonItem::new("[/]", "Filter"),
    RibbonItem::new("[o]", "Open"),
    RibbonItem::new("[e]", "Export"),
    RibbonItem::new("[r]", "Sync"),
    RibbonItem::new("[q]", "Quit"),
];

const REPOS_VIEW_ITEMS: &[RibbonItem] = &[
    RibbonItem::new("[Enter/i]", "Detail"),
    RibbonItem::new("[Space]", "Select"),
    RibbonItem::new("[m]", "Lists"),
    RibbonItem::new("[/]", "Filter"),
    RibbonItem::new("[o]", "Open"),
    RibbonItem::new("[e]", "Export"),
    RibbonItem::new("[r]", "Sync"),
    RibbonItem::new("[a]", "Account"),
    RibbonItem::new("[q]", "Quit"),
];

const SYNCING_ITEMS: &[RibbonItem] = &[
    RibbonItem::new("[j/k]", "Navigate"),
    RibbonItem::new("[Tab]", "Pane"),
    RibbonItem::new("[q]", "Quit"),
];

fn ribbon_items(ctx: RibbonContext) -> &'static [RibbonItem] {
    match ctx {
        RibbonContext::Syncing => SYNCING_ITEMS,
        RibbonContext::SelectionAndUnsaved { .. } => SELECTION_AND_UNSAVED_ITEMS,
        RibbonContext::SelectionMode { .. } => SELECTION_MODE_ITEMS,
        RibbonContext::UnsavedOrder => UNSAVED_ORDER_ITEMS,
        RibbonContext::ViewsFocused => VIEWS_FOCUSED_ITEMS,
        RibbonContext::ListsFocused => LISTS_FOCUSED_ITEMS,
        RibbonContext::ReposFocused { in_star_list: true } => REPOS_IN_LIST_ITEMS,
        RibbonContext::ReposFocused {
            in_star_list: false,
        } => REPOS_VIEW_ITEMS,
    }
}

/// Builds a width-aware, priority-ordered keybinding ribbon line that never exceeds
/// `max_width` display columns and never clips a hint mid-word.
fn build_ribbon_line(ctx: RibbonContext, max_width: u16, palette: &ThemePalette) -> Line<'static> {
    let available = usize::from(max_width);
    let help_width = HELP_ITEM.display_width();

    if available < help_width {
        return Line::default();
    }

    if available == help_width {
        return Line::from(vec![
            Span::styled(HELP_ITEM.key, HELP_ITEM.key_style(palette)),
            Span::raw(" "),
            Span::raw(HELP_ITEM.label),
        ]);
    }

    // Reserve 1-column leading margin and trailing `[?] Help`.
    let mut spans = vec![Span::raw(" ")];
    let mut used = 1usize;
    let mut has_items = false;

    for item in ribbon_items(ctx) {
        let item_w = item.display_width();
        let sep_before = usize::from(has_items);
        // After adding this item, we still need 1 space + help_width for `[?] Help`.
        let needed = used + sep_before + item_w + 1 + help_width;
        if needed <= available {
            if has_items {
                spans.push(Span::raw(" "));
                used += 1;
            }
            spans.push(Span::styled(item.key, item.key_style(palette)));
            spans.push(Span::raw(" "));
            spans.push(Span::raw(item.label));
            used += item_w;
            has_items = true;
        }
    }

    if has_items {
        spans.push(Span::raw(" "));
    }
    spans.push(Span::styled(HELP_ITEM.key, HELP_ITEM.key_style(palette)));
    spans.push(Span::raw(" "));
    spans.push(Span::raw(HELP_ITEM.label));

    Line::from(spans)
}

/// Collapses whitespace/newlines to single spaces and truncates `text` to at most
/// `max_chars` characters on valid UTF-8 boundaries, appending `"..."` when truncated.
#[must_use]
pub fn truncate_single_line(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    let normalized = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let char_count = normalized.chars().count();
    if char_count <= max_chars {
        return normalized;
    }
    if max_chars <= 3 {
        return ".".repeat(max_chars);
    }
    let mut out: String = normalized.chars().take(max_chars - 3).collect();
    out.push_str("...");
    out
}

/// Renders the bottom detail pane (selected repository Star List memberships + full wrapped
/// description filling the dynamic pane height) and the contextual keybinding footer.
pub fn render(
    frame: &mut Frame,
    area: Rect,
    state: &AppState,
    selected_repo: Option<&Repository>,
    palette: &ThemePalette,
) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(area);

    let (title, lines) = if let Some(repo) = selected_repo {
        let raw_desc = repo
            .description
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or("No description.");
        let list_names = state.list_names_for_repo(repo);
        let memberships = if list_names.is_empty() {
            "Uncategorized".to_owned()
        } else {
            list_names
                .iter()
                .map(|name| format!("[{name}]"))
                .collect::<Vec<_>>()
                .join(" ")
        };
        let lists_line = format!("Lists: {memberships}");
        (
            format!(" {} ", repo.name_with_owner),
            vec![
                Line::from(Span::styled(lists_line, palette.muted())),
                Line::from(raw_desc),
            ],
        )
    } else if state.is_first_load_syncing() {
        (" Details ".to_owned(), Vec::new())
    } else {
        (
            " Details ".to_owned(),
            vec![Line::from(Span::styled(
                "No repository selected.",
                palette.muted(),
            ))],
        )
    };

    let detail = Paragraph::new(lines).wrap(Wrap { trim: true }).block(
        palette
            .rounded_block(&title, false)
            .padding(ratatui::widgets::Padding::horizontal(1)),
    );
    frame.render_widget(detail, chunks[0]);

    let ribbon_ctx = RibbonContext::from_state(state);
    let footer = Paragraph::new(build_ribbon_line(ribbon_ctx, chunks[1].width, palette))
        .style(palette.surface_style());
    frame.render_widget(footer, chunks[1]);
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::*;
    use crate::domain::{RateLimit, Repository};

    #[test]
    fn detail_pane_wraps_long_description_and_omits_rate_limit() {
        let mut state = AppState::new();
        state.rate_limit = Some(RateLimit {
            limit: 5000,
            remaining: 4999,
            reset_at: "2026-12-21T12:00:00Z".to_owned(),
        });
        state.repos.push(Repository {
            id: "R1".to_owned(),
            name_with_owner: "owner/long-desc-repo".to_owned(),
            description: Some(
                "This is a deliberately long repository description that should wrap across multiple lines inside the bottom detail pane without clipping mid-sentence."
                    .to_owned(),
            ),
            url: "https://github.com/owner/long-desc-repo".to_owned(),
            stargazer_count: 42,
            primary_language: Some("Rust".to_owned()),
            topics: vec!["tui".to_owned(), "rust".to_owned()],
            updated_at: "2026-12-21T00:00:00Z".to_owned(),
            starred_at: "2026-12-20T00:00:00Z".to_owned(),
            list_ids: Vec::new(),
        });

        let backend = TestBackend::new(70, 9);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal
            .draw(|f| {
                render(
                    f,
                    f.area(),
                    &state,
                    state.selected_repository(),
                    &crate::ui::theme::palette(state.theme),
                );
            })
            .expect("draw");
        let text: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect();

        assert!(text.contains("owner/long-desc-repo"));
        assert!(text.contains("Lists: Uncategorized"));
        assert!(text.contains("multiple lines"));
        assert!(!text.contains("Topics:"));
        assert!(!text.contains("Rate Limit"));
        assert!(!text.contains("4999/5000"));
    }

    #[test]
    fn truncate_single_line_handles_unicode_and_small_widths() {
        assert_eq!(truncate_single_line("hello\nworld", 20), "hello world");
        assert_eq!(truncate_single_line("abcdef", 5), "ab...");
        assert_eq!(truncate_single_line("abcdef", 3), "...");
        assert_eq!(truncate_single_line("café résumé", 7), "café...");
        assert_eq!(truncate_single_line("abc", 0), "");
    }

    #[test]
    fn ribbon_context_priority_and_rendering() {
        use crate::domain::StarList;

        let mut state = AppState::new();
        state.lists.push(StarList {
            id: "L1".to_owned(),
            name: "Rust".to_owned(),
            description: None,
            is_private: false,
            repo_ids: vec!["R1".to_owned(), "R2".to_owned()],
        });

        // 1. ViewsFocused (All Stars)
        state.focus = PaneFocus::Lists;
        state.selected_sidebar = 0;
        assert_eq!(
            RibbonContext::from_state(&state),
            RibbonContext::ViewsFocused
        );

        // 2. ListsFocused (Star List)
        state.selected_sidebar = 2;
        assert_eq!(
            RibbonContext::from_state(&state),
            RibbonContext::ListsFocused
        );

        // 3. ReposFocused inside Star List
        state.focus = PaneFocus::Repos;
        assert_eq!(
            RibbonContext::from_state(&state),
            RibbonContext::ReposFocused { in_star_list: true }
        );

        // 4. UnsavedOrder takes precedence over normal ReposFocused
        state
            .staged_orders
            .insert("L1".to_owned(), vec!["R2".to_owned(), "R1".to_owned()]);
        assert_eq!(
            RibbonContext::from_state(&state),
            RibbonContext::UnsavedOrder
        );

        // 5. Combined SelectionAndUnsaved when both are active
        state.selected_repo_ids.insert("R1".to_owned());
        state.selected_repo_ids.insert("R2".to_owned());
        assert_eq!(
            RibbonContext::from_state(&state),
            RibbonContext::SelectionAndUnsaved { count: 2 }
        );

        // Render SelectionAndUnsaved on a narrow 80-col terminal without panic, keeping [Enter/i] visible
        let backend = TestBackend::new(80, 6);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal
            .draw(|f| {
                render(
                    f,
                    f.area(),
                    &state,
                    state.selected_repository(),
                    &crate::ui::theme::palette(state.theme),
                );
            })
            .expect("draw");
        let text: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect();
        assert!(text.contains("[m] Assign"));
        assert!(text.contains("[p] Push"));
        assert!(text.contains("[z] Reset"));
        assert!(text.contains("[Enter/i] Detail"));
    }

    #[test]
    fn clearing_selection_reveals_unsaved_order_ribbon_immediately() {
        let mut state = AppState::default();
        state.lists.push(crate::domain::StarList {
            id: "L1".to_owned(),
            name: "Rust".to_owned(),
            description: None,
            is_private: false,
            repo_ids: vec!["R1".to_owned(), "R2".to_owned()],
        });
        state.selected_sidebar = 2;
        state.focus = PaneFocus::Repos;
        state
            .staged_orders
            .insert("L1".to_owned(), vec!["R2".to_owned(), "R1".to_owned()]);
        state.selected_repo_ids.insert("R1".to_owned());

        assert_eq!(
            RibbonContext::from_state(&state),
            RibbonContext::SelectionAndUnsaved { count: 1 }
        );
        state.selected_repo_ids.clear();
        assert_eq!(
            RibbonContext::from_state(&state),
            RibbonContext::UnsavedOrder
        );
    }

    #[test]
    fn responsive_ribbon_never_overflows_and_preserves_help_fallback() {
        let contexts = [
            RibbonContext::SelectionAndUnsaved { count: 2 },
            RibbonContext::SelectionMode { count: 1 },
            RibbonContext::UnsavedOrder,
            RibbonContext::ViewsFocused,
            RibbonContext::ListsFocused,
            RibbonContext::ReposFocused { in_star_list: true },
            RibbonContext::ReposFocused {
                in_star_list: false,
            },
        ];

        for ctx in contexts {
            for width in 0u16..=200 {
                let p = crate::ui::theme::palette(crate::domain::ThemeId::default());
                let line = build_ribbon_line(ctx, width, &p);
                assert!(
                    line.width() <= usize::from(width),
                    "ribbon overflowed width {width} for {ctx:?}: width={}",
                    line.width()
                );

                let rendered: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
                if width < 8 {
                    assert!(
                        rendered.is_empty(),
                        "expected empty ribbon for width {width}, got {rendered:?}"
                    );
                } else {
                    assert!(
                        rendered.ends_with("[?] Help"),
                        "expected [?] Help fallback at width {width} for {ctx:?}, got {rendered:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn responsive_ribbon_prioritizes_mode_actions_on_narrow_and_shows_all_on_wide() {
        let p = crate::ui::theme::palette(crate::domain::ThemeId::default());
        // Narrow width: UnsavedOrder retains Push & Reset before Sort & Reverse.
        let narrow = build_ribbon_line(RibbonContext::UnsavedOrder, 36, &p);
        let narrow_text: String = narrow.spans.iter().map(|s| s.content.as_ref()).collect();
        assert!(narrow_text.contains("[p] Push"));
        assert!(narrow_text.contains("[z] Reset"));
        assert!(narrow_text.ends_with("[?] Help"));
        assert!(!narrow_text.contains("[v] Reverse"));

        // Wide width: ReposFocused in Star List shows all hints including [q] Quit and [?] Help.
        let wide = build_ribbon_line(RibbonContext::ReposFocused { in_star_list: true }, 160, &p);
        let wide_text: String = wide.spans.iter().map(|s| s.content.as_ref()).collect();
        assert!(wide_text.contains("[Enter/i] Detail"));
        assert!(wide_text.contains("Reorder"));
        assert!(wide_text.contains("[q] Quit"));
        assert!(wide_text.ends_with("[?] Help"));
    }

    #[test]
    fn syncing_ribbon_hides_mutation_hints_and_takes_highest_priority() {
        let mut state = AppState::new();
        state.sync_status = SyncStatus::Loading;
        state.selected_repo_ids.insert("R1".to_owned());
        assert_eq!(RibbonContext::from_state(&state), RibbonContext::Syncing);

        let p = crate::ui::theme::palette(crate::domain::ThemeId::default());
        let line = build_ribbon_line(RibbonContext::Syncing, 160, &p);
        let text: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
        assert!(text.contains("[q] Quit"));
        assert!(text.ends_with("[?] Help"));
        for forbidden in [
            "New", "Edit", "Delete", "Lists", "Push", "Sort", "Reverse", "Reset", "Reorder",
        ] {
            assert!(
                !text.contains(forbidden),
                "syncing ribbon must not contain mutation hint {forbidden:?}, got {text:?}"
            );
        }
    }
}

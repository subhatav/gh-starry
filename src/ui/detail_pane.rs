use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};

use crate::app::{AppState, PaneFocus, SidebarEntry};
use crate::domain::Repository;
use crate::ui::theme;

/// Pure view-model representing the active bottom keybinding ribbon mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RibbonContext {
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
        if !state.selected_repo_ids.is_empty() {
            return Self::SelectionMode {
                count: state.selected_repo_ids.len(),
            };
        }

        let active_entry = state.active_sidebar_entry();
        if let SidebarEntry::List(idx) = active_entry
            && let Some(list) = state.lists.get(idx)
            && state.is_list_dirty(&list.id)
        {
            return Self::UnsavedOrder;
        }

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

fn build_ribbon_line(ctx: RibbonContext) -> Line<'static> {
    match ctx {
        RibbonContext::SelectionMode { count } => Line::from(Span::styled(
            format!(" {count} selected | [m] Assign to Lists  [Space] Toggle  [Esc] Clear "),
            theme::selection_ribbon(),
        )),
        RibbonContext::UnsavedOrder => Line::from(vec![
            Span::styled(" UNSAVED ORDER ", theme::unsaved_ribbon_hint()),
            Span::raw("| "),
            Span::styled("[p] ", theme::unsaved_ribbon_hint()),
            Span::raw("Push Order "),
            Span::styled("[u] ", theme::unsaved_ribbon_hint()),
            Span::raw("Undo "),
            Span::styled("[Alt+↑/↓] ", theme::key_hint()),
            Span::raw("Reorder "),
            Span::styled("[s] ", theme::key_hint()),
            Span::raw("Sort "),
            Span::styled("[v] ", theme::key_hint()),
            Span::raw("Reverse "),
            Span::styled("[?] ", theme::key_hint()),
            Span::raw("Help"),
        ]),
        RibbonContext::ViewsFocused => Line::from(vec![
            Span::styled(" [j/k] ", theme::key_hint()),
            Span::raw("Nav "),
            Span::styled("[Tab/Enter] ", theme::key_hint()),
            Span::raw("Repos "),
            Span::styled("[/] ", theme::key_hint()),
            Span::raw("Filter "),
            Span::styled("[r] ", theme::key_hint()),
            Span::raw("Sync "),
            Span::styled("[e] ", theme::key_hint()),
            Span::raw("Export "),
            Span::styled("[a] ", theme::key_hint()),
            Span::raw("Account "),
            Span::styled("[?] ", theme::key_hint()),
            Span::raw("Help"),
        ]),
        RibbonContext::ListsFocused => Line::from(vec![
            Span::styled(" [n] ", theme::key_hint()),
            Span::raw("New "),
            Span::styled("[c] ", theme::key_hint()),
            Span::raw("Rename "),
            Span::styled("[d] ", theme::key_hint()),
            Span::raw("Delete "),
            Span::styled("[Tab/Enter] ", theme::key_hint()),
            Span::raw("Repos "),
            Span::styled("[r] ", theme::key_hint()),
            Span::raw("Sync "),
            Span::styled("[e] ", theme::key_hint()),
            Span::raw("Export "),
            Span::styled("[?] ", theme::key_hint()),
            Span::raw("Help"),
        ]),
        RibbonContext::ReposFocused { in_star_list: true } => Line::from(vec![
            Span::styled(" [Enter/i] ", theme::key_hint()),
            Span::raw("Detail "),
            Span::styled("[Space] ", theme::key_hint()),
            Span::raw("Select "),
            Span::styled("[m] ", theme::key_hint()),
            Span::raw("Lists "),
            Span::styled("[Alt+↑/↓] ", theme::key_hint()),
            Span::raw("Reorder "),
            Span::styled("[s] ", theme::key_hint()),
            Span::raw("Sort "),
            Span::styled("[v] ", theme::key_hint()),
            Span::raw("Reverse "),
            Span::styled("[/] ", theme::key_hint()),
            Span::raw("Filter "),
            Span::styled("[o] ", theme::key_hint()),
            Span::raw("Open "),
            Span::styled("[?] ", theme::key_hint()),
            Span::raw("Help"),
        ]),
        RibbonContext::ReposFocused {
            in_star_list: false,
        } => Line::from(vec![
            Span::styled(" [Enter/i] ", theme::key_hint()),
            Span::raw("Detail "),
            Span::styled("[Space] ", theme::key_hint()),
            Span::raw("Select "),
            Span::styled("[m] ", theme::key_hint()),
            Span::raw("Lists "),
            Span::styled("[/] ", theme::key_hint()),
            Span::raw("Filter "),
            Span::styled("[o] ", theme::key_hint()),
            Span::raw("Open "),
            Span::styled("[e] ", theme::key_hint()),
            Span::raw("Export "),
            Span::styled("[r] ", theme::key_hint()),
            Span::raw("Sync "),
            Span::styled("[?] ", theme::key_hint()),
            Span::raw("Help"),
        ]),
    }
}

/// Renders the bottom detail pane (selected repository wrapped description + memberships)
/// and the contextual keybinding footer (status and rate limit live in the Top Header Bar).
pub fn render(frame: &mut Frame, area: Rect, state: &AppState, selected_repo: Option<&Repository>) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(5), Constraint::Length(1)])
        .split(area);

    let (title, lines) = if let Some(repo) = selected_repo {
        let desc = repo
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
        let mut header_parts = vec![
            Span::styled("Lists: ", theme::muted()),
            Span::raw(memberships),
        ];
        if !repo.topics.is_empty() {
            header_parts.push(Span::styled(
                format!("  |  Topics: {}", repo.topics.join(", ")),
                theme::muted(),
            ));
        }
        (
            format!(" {} ", repo.name_with_owner),
            vec![Line::from(header_parts), Line::from(desc)],
        )
    } else {
        (
            " Details ".to_owned(),
            vec![Line::from(Span::styled(
                "No repository selected.",
                theme::muted(),
            ))],
        )
    };

    let detail = Paragraph::new(lines)
        .block(theme::rounded_block(&title, false))
        .wrap(Wrap { trim: true });
    frame.render_widget(detail, chunks[0]);

    let ribbon_ctx = RibbonContext::from_state(state);
    let footer = Paragraph::new(build_ribbon_line(ribbon_ctx));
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

        let backend = TestBackend::new(70, 6);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal
            .draw(|f| render(f, f.area(), &state, state.selected_repository()))
            .expect("draw");
        let text: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect();

        assert!(text.contains("owner/long-desc-repo"));
        assert!(text.contains("multiple lines"));
        assert!(!text.contains("Rate Limit"));
        assert!(!text.contains("4999/5000"));
    }

    #[test]
    fn ribbon_context_priority_and_rendering() {
        use crate::domain::StarList;

        let mut state = AppState::new();
        state.lists.push(StarList {
            id: "L1".to_owned(),
            name: "Rust".to_owned(),
            description: None,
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

        // 5. SelectionMode takes highest precedence over UnsavedOrder
        state.selected_repo_ids.insert("R1".to_owned());
        state.selected_repo_ids.insert("R2".to_owned());
        assert_eq!(
            RibbonContext::from_state(&state),
            RibbonContext::SelectionMode { count: 2 }
        );

        // Render SelectionMode on a narrow 60-col terminal without panic
        let backend = TestBackend::new(60, 6);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal
            .draw(|f| render(f, f.area(), &state, state.selected_repository()))
            .expect("draw");
        let text: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect();
        assert!(text.contains("2 selected"));
        assert!(text.contains("[m] Assign"));
    }

    #[test]
    fn clearing_selection_reveals_unsaved_order_ribbon_immediately() {
        let mut state = AppState::default();
        state.lists.push(crate::domain::StarList {
            id: "L1".to_owned(),
            name: "Rust".to_owned(),
            description: None,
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
            RibbonContext::SelectionMode { count: 1 }
        );
        state.selected_repo_ids.clear();
        assert_eq!(
            RibbonContext::from_state(&state),
            RibbonContext::UnsavedOrder
        );
    }
}

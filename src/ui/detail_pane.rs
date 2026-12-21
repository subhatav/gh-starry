use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};

use crate::app::AppState;
use crate::ui::theme;

/// Renders the bottom detail pane (selected repository wrapped description + memberships)
/// and the contextual keybinding footer (status and rate limit live in the Top Header Bar).
pub fn render(frame: &mut Frame, area: Rect, state: &AppState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(5), Constraint::Length(1)])
        .split(area);

    let (title, lines) = if let Some(repo) = state.selected_repository() {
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

    let footer = Paragraph::new(Line::from(vec![
        Span::styled(" [j/k] ", theme::key_hint()),
        Span::raw("Nav "),
        Span::styled("[Tab] ", theme::key_hint()),
        Span::raw("Pane "),
        Span::styled("[Enter/i] ", theme::key_hint()),
        Span::raw("Detail "),
        Span::styled("[[/]] ", theme::key_hint()),
        Span::raw("Resize "),
        Span::styled("[m] ", theme::key_hint()),
        Span::raw("Lists "),
        Span::styled("[s/S] ", theme::key_hint()),
        Span::raw("Sort "),
        Span::styled("[/] ", theme::key_hint()),
        Span::raw("Filter "),
        Span::styled("[e] ", theme::key_hint()),
        Span::raw("Export "),
        Span::styled("[o] ", theme::key_hint()),
        Span::raw("Open "),
        Span::styled("[?] ", theme::key_hint()),
        Span::raw("Help"),
    ]));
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
            .draw(|f| render(f, f.area(), &state))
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
}

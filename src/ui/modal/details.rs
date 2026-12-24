use ratatui::Frame;
use ratatui::text::{Line, Span};

use super::render_scrollable_modal;
use crate::app::AppState;
use crate::ui::theme;

pub(super) fn render_list_detail(frame: &mut Frame, state: &AppState, scroll: u16) {
    let (name, description, privacy_label, repo_count) = match state.active_sidebar_entry() {
        crate::app::SidebarEntry::AllStars => (
            "All Starred",
            "All your starred GitHub repositories",
            None,
            state.repos.len(),
        ),
        crate::app::SidebarEntry::Uncategorized => (
            "Uncategorized",
            "Starred repositories not assigned to any Star List",
            None,
            state.repos.iter().filter(|r| r.list_ids.is_empty()).count(),
        ),
        crate::app::SidebarEntry::List(idx) => {
            let Some(list) = state.lists.get(idx) else {
                return;
            };
            let desc = list
                .description
                .as_deref()
                .filter(|s| !s.is_empty())
                .unwrap_or("No description");
            let privacy = if list.is_private { "Private" } else { "Public" };
            (list.name.as_str(), desc, Some(privacy), list.repo_ids.len())
        }
    };

    let mut badge_spans = vec![Span::styled(
        format!(" Repos: {repo_count} "),
        theme::badge_stars(),
    )];
    if let Some(privacy) = privacy_label {
        badge_spans.push(Span::raw(" "));
        badge_spans.push(Span::styled(format!(" {privacy} "), theme::badge_list()));
    }

    let desc_style = if description == "No description" {
        theme::muted()
    } else {
        ratatui::style::Style::default()
    };

    let lines = vec![
        Line::from(Span::styled(name, theme::header_title())),
        Line::from(badge_spans),
        Line::from(""),
        Line::from(Span::styled("Description", theme::section_label())),
        Line::from(Span::styled(description, desc_style)),
    ];

    let footer = Line::from(vec![
        Span::styled("[j/k] ", theme::key_hint()),
        Span::raw("Scroll  "),
        Span::styled("[Esc/q/Enter/i] ", theme::key_hint()),
        Span::raw("Close"),
    ]);

    render_scrollable_modal(
        frame,
        " List Details ",
        lines,
        scroll,
        Some(footer),
        theme::modal_border(),
    );
}

pub(super) fn build_repo_detail_lines<'a>(
    repo: &'a crate::domain::Repository,
    list_names: &[&'a str],
) -> Vec<Line<'a>> {
    let desc = repo
        .description
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or("No description.");

    let mut badge_spans = vec![Span::styled(
        format!(" Stars: {} ", repo.stargazer_count),
        theme::badge_stars(),
    )];
    if let Some(lang) = repo.primary_language.as_deref().filter(|s| !s.is_empty()) {
        badge_spans.push(Span::raw(" "));
        badge_spans.push(Span::styled(format!(" {lang} "), theme::badge_language()));
    }
    let updated_date = repo
        .updated_at
        .get(..10)
        .unwrap_or(repo.updated_at.as_str());
    if !updated_date.is_empty() {
        badge_spans.push(Span::raw("  "));
        badge_spans.push(Span::styled(
            format!("Updated: {updated_date}"),
            theme::muted(),
        ));
    }

    let mut lines: Vec<Line<'a>> = vec![
        Line::from(Span::styled(&repo.name_with_owner, theme::header_title())),
        Line::from(badge_spans),
        Line::from(vec![
            Span::styled("URL: ", theme::muted()),
            Span::styled(&repo.url, theme::key_hint()),
        ]),
        Line::from(""),
    ];

    let mut list_spans = vec![Span::styled("Lists: ", theme::section_label())];
    if list_names.is_empty() {
        list_spans.push(Span::styled("Uncategorized", theme::muted()));
    } else {
        for (idx, name) in list_names.iter().enumerate() {
            if idx > 0 {
                list_spans.push(Span::raw(" "));
            }
            list_spans.push(Span::styled(format!(" {name} "), theme::badge_list()));
        }
    }
    lines.push(Line::from(list_spans));

    if !repo.topics.is_empty() {
        let mut topic_spans = vec![Span::styled("Topics: ", theme::section_label())];
        for (idx, topic) in repo.topics.iter().enumerate() {
            if idx > 0 {
                topic_spans.push(Span::raw(" "));
            }
            topic_spans.push(Span::styled(format!(" {topic} "), theme::badge_topic()));
        }
        lines.push(Line::from(topic_spans));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Description",
        theme::section_label(),
    )));
    lines.push(Line::from(desc));
    lines
}

pub(super) fn render_repo_detail(frame: &mut Frame, state: &AppState, scroll: u16) {
    let Some(repo) = state.selected_repository() else {
        return;
    };

    let list_names = state.list_names_for_repo(repo);
    let lines = build_repo_detail_lines(repo, &list_names);

    let footer = Line::from(vec![
        Span::styled("[j/k] ", theme::key_hint()),
        Span::raw("Scroll  "),
        Span::styled("[Esc/q/Enter/i] ", theme::key_hint()),
        Span::raw("Close"),
    ]);

    render_scrollable_modal(
        frame,
        " Repository Details ",
        lines,
        scroll,
        Some(footer),
        theme::modal_border(),
    );
}

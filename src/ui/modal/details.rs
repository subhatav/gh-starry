use ratatui::Frame;
use ratatui::text::{Line, Span};

use super::render_scrollable_modal;
use crate::app::AppState;
use crate::ui::theme::ThemePalette;

pub(super) fn render_list_detail(
    frame: &mut Frame,
    state: &AppState,
    scroll: u16,
    palette: &ThemePalette,
) {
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
        palette.badge_stars(),
    )];
    if let Some(privacy) = privacy_label {
        badge_spans.push(Span::raw(" "));
        badge_spans.push(Span::styled(format!(" {privacy} "), palette.badge_list()));
    }

    let desc_style = if description == "No description" {
        palette.muted()
    } else {
        ratatui::style::Style::default()
    };

    let lines = vec![
        Line::from(Span::styled(name, palette.header_title())),
        Line::from(badge_spans),
        Line::from(""),
        Line::from(Span::styled("Description", palette.section_label())),
        Line::from(Span::styled(description, desc_style)),
    ];

    let footer = Line::from(vec![
        Span::styled("[j/k] ", palette.key_hint()),
        Span::raw("Scroll  "),
        Span::styled("[Esc/q/Enter/i] ", palette.key_hint()),
        Span::raw("Close"),
    ]);

    render_scrollable_modal(
        frame,
        " List Details ",
        lines,
        scroll,
        Some(footer),
        palette.modal_border(),
        palette,
    );
}

pub(super) fn build_repo_detail_lines<'a>(
    repo: &'a crate::domain::Repository,
    list_names: &[&'a str],
    palette: &ThemePalette,
) -> Vec<Line<'a>> {
    let desc = repo
        .description
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or("No description.");

    let mut badge_spans = vec![Span::styled(
        format!(" Stars: {} ", repo.stargazer_count),
        palette.badge_stars(),
    )];
    if let Some(lang) = repo.primary_language.as_deref().filter(|s| !s.is_empty()) {
        badge_spans.push(Span::raw(" "));
        badge_spans.push(Span::styled(format!(" {lang} "), palette.badge_language()));
    }
    let updated_date = repo
        .updated_at
        .get(..10)
        .unwrap_or(repo.updated_at.as_str());
    if !updated_date.is_empty() {
        badge_spans.push(Span::raw("  "));
        badge_spans.push(Span::styled(
            format!("Updated: {updated_date}"),
            palette.muted(),
        ));
    }

    let mut lines: Vec<Line<'a>> = vec![
        Line::from(Span::styled(&repo.name_with_owner, palette.header_title())),
        Line::from(badge_spans),
        Line::from(vec![
            Span::styled("URL: ", palette.muted()),
            Span::styled(&repo.url, palette.key_hint()),
        ]),
        Line::from(""),
    ];

    let mut list_spans = vec![Span::styled("Lists: ", palette.section_label())];
    if list_names.is_empty() {
        list_spans.push(Span::styled("Uncategorized", palette.muted()));
    } else {
        for (idx, name) in list_names.iter().enumerate() {
            if idx > 0 {
                list_spans.push(Span::raw(" "));
            }
            list_spans.push(Span::styled(format!(" {name} "), palette.badge_list()));
        }
    }
    lines.push(Line::from(list_spans));

    if !repo.topics.is_empty() {
        let mut topic_spans = vec![Span::styled("Topics: ", palette.section_label())];
        for (idx, topic) in repo.topics.iter().enumerate() {
            if idx > 0 {
                topic_spans.push(Span::raw(" "));
            }
            topic_spans.push(Span::styled(format!(" {topic} "), palette.badge_topic()));
        }
        lines.push(Line::from(topic_spans));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Description",
        palette.section_label(),
    )));
    lines.push(Line::from(desc));
    lines
}

pub(super) fn render_repo_detail(
    frame: &mut Frame,
    state: &AppState,
    scroll: u16,
    palette: &ThemePalette,
) {
    let Some(repo) = state.selected_repository() else {
        return;
    };

    let list_names = state.list_names_for_repo(repo);
    let lines = build_repo_detail_lines(repo, &list_names, palette);

    let footer = Line::from(vec![
        Span::styled("[j/k] ", palette.key_hint()),
        Span::raw("Scroll  "),
        Span::styled("[Esc/q/Enter/i] ", palette.key_hint()),
        Span::raw("Close"),
    ]);

    render_scrollable_modal(
        frame,
        " Repository Details ",
        lines,
        scroll,
        Some(footer),
        palette.modal_border(),
        palette,
    );
}

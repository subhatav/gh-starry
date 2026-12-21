use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap};

use super::{compute_paragraph_modal_dims, lines_wrapped_height};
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
        Line::from(""),
        Line::from(vec![
            Span::styled("[j/k] ", theme::key_hint()),
            Span::raw("Scroll  "),
            Span::styled("[Esc/q/Enter/i] ", theme::key_hint()),
            Span::raw("Close"),
        ]),
    ];

    let title = " List Details ";
    let dims = compute_paragraph_modal_dims(title, &lines, frame.area());
    let total_rows = lines_wrapped_height(&lines, dims.inner_width);
    let max_scroll = total_rows.saturating_sub(dims.inner_height);
    let clamped_scroll = scroll.min(max_scroll);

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

/// Computes a centered Repo Detail modal `Rect` sized by `width_pct` (35..=95) and optional
/// `height_pct` (25..=95; `None` = compact content-fit height capped at 65% of terminal height),
/// clamped safely so tiny terminals never panic or collapse.
#[must_use]
pub fn compute_detail_modal_rect(
    area: Rect,
    width_pct: u16,
    height_pct: Option<u16>,
    content_rows: u16,
) -> Rect {
    let w_pct = width_pct.clamp(
        crate::app::state::MIN_REPO_DETAIL_WIDTH_PCT,
        crate::app::state::MAX_REPO_DETAIL_WIDTH_PCT,
    );
    let raw_w = (u32::from(area.width) * u32::from(w_pct)) / 100;
    let min_w = area.width.min(24);
    let width = u16::try_from(raw_w)
        .unwrap_or(area.width)
        .clamp(min_w, area.width);

    let min_h = area.height.min(10);
    let height = if let Some(h_pct) = height_pct {
        let clamped_h_pct = h_pct.clamp(
            crate::app::state::MIN_REPO_DETAIL_HEIGHT_PCT,
            crate::app::state::MAX_REPO_DETAIL_HEIGHT_PCT,
        );
        let raw_h = (u32::from(area.height) * u32::from(clamped_h_pct)) / 100;
        u16::try_from(raw_h)
            .unwrap_or(area.height)
            .clamp(min_h, area.height)
    } else {
        let raw_max_h = (u32::from(area.height) * 65) / 100;
        let max_default_h = u16::try_from(raw_max_h)
            .unwrap_or(area.height)
            .clamp(min_h, area.height);
        content_rows.saturating_add(3).clamp(min_h, max_default_h)
    };

    let x = area.x.saturating_add(area.width.saturating_sub(width) / 2);
    let y = area
        .y
        .saturating_add(area.height.saturating_sub(height) / 2);
    Rect {
        x,
        y,
        width,
        height,
    }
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

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Description",
        theme::section_label(),
    )));
    lines.push(Line::from(desc));
    lines
}

pub(super) fn render_repo_detail(
    frame: &mut Frame,
    state: &AppState,
    scroll: u16,
    width_pct: u16,
    height_pct: Option<u16>,
) {
    let Some(repo) = state.selected_repository() else {
        return;
    };

    let list_names = state.list_names_for_repo(repo);
    let lines = build_repo_detail_lines(repo, &list_names);

    let probe_rect = compute_detail_modal_rect(frame.area(), width_pct, height_pct, 1);
    let probe_inner_w = probe_rect.width.saturating_sub(2).max(1);
    let total_rows = lines_wrapped_height(&lines, probe_inner_w);
    let rect = compute_detail_modal_rect(frame.area(), width_pct, height_pct, total_rows);

    // Reserve 2 rows for borders + 1 row for pinned footer
    let body_height = rect.height.saturating_sub(3).max(1);
    let max_scroll = total_rows.saturating_sub(body_height);
    let clamped_scroll = scroll.min(max_scroll);

    let size_label = match height_pct {
        Some(h) => format!("{width_pct}%×{h}%"),
        None => format!("{width_pct}%×fit"),
    };
    let scroll_cue = if max_scroll > 0 {
        let up = if clamped_scroll > 0 { "↑" } else { " " };
        let down = if clamped_scroll < max_scroll {
            "↓"
        } else {
            " "
        };
        format!(
            " {up}{down} {}/{} · {size_label} ",
            clamped_scroll.saturating_add(1),
            max_scroll.saturating_add(1),
        )
    } else {
        format!(" {size_label} ")
    };

    let block = Block::default()
        .title(" Repository Details ")
        .title_top(Line::from(Span::styled(scroll_cue, theme::muted())).right_aligned())
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme::modal_border());

    frame.render_widget(Clear, rect);
    let inner = block.inner(rect);
    frame.render_widget(block, rect);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(inner);

    let body = Paragraph::new(lines)
        .wrap(Wrap { trim: true })
        .scroll((clamped_scroll, 0));
    frame.render_widget(body, chunks[0]);

    let footer = Paragraph::new(Line::from(vec![
        Span::styled("[j/k] ", theme::key_hint()),
        Span::raw("Scroll  "),
        Span::styled("[ / ] ", theme::key_hint()),
        Span::raw("Width  "),
        Span::styled("[-/+] ", theme::key_hint()),
        Span::raw("Height  "),
        Span::styled("[0] ", theme::key_hint()),
        Span::raw("Reset  "),
        Span::styled("[Esc/q] ", theme::key_hint()),
        Span::raw("Close"),
    ]));
    frame.render_widget(footer, chunks[1]);
}

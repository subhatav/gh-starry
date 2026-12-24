mod details;
mod forms;
mod help;
mod theme_picker;

use details::{render_list_detail, render_repo_detail};
use forms::{render_account_auth, render_export, render_list_form_modal, render_manage_lists};
use help::render_help_modal;
use theme_picker::render_theme_picker;

use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Borders, Clear, Gauge, List, ListItem, ListState, Paragraph, Wrap,
};

use crate::app::{AppState, ModalState};
use crate::domain::SortMode;
use crate::ui::theme::ThemePalette;

/// Semantic role of a modal footer key hint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyHintKind {
    Primary,
    Destructive,
    Cancel,
    Navigation,
}

/// One standardized keycap + action label entry for a modal footer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModalKeyHint {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: KeyHintKind,
}

impl ModalKeyHint {
    #[must_use]
    pub const fn primary(key: &'static str, label: &'static str) -> Self {
        Self {
            key,
            label,
            kind: KeyHintKind::Primary,
        }
    }

    #[must_use]
    pub const fn destructive(key: &'static str, label: &'static str) -> Self {
        Self {
            key,
            label,
            kind: KeyHintKind::Destructive,
        }
    }

    #[must_use]
    pub const fn cancel(key: &'static str, label: &'static str) -> Self {
        Self {
            key,
            label,
            kind: KeyHintKind::Cancel,
        }
    }

    #[must_use]
    pub const fn nav(key: &'static str, label: &'static str) -> Self {
        Self {
            key,
            label,
            kind: KeyHintKind::Navigation,
        }
    }

    #[must_use]
    fn display_width(self) -> usize {
        // "[{key}] {label}"
        self.key
            .chars()
            .count()
            .saturating_add(3)
            .saturating_add(self.label.chars().count())
    }
}

/// Renders the standardized modal footer:
/// - A subtle top horizontal divider (`─`) separating modal body from footer
/// - Adaptive single-line layout that wraps cleanly to balanced multi-line rows when narrow
/// - Bracketed keycaps (`[Enter]`, `[Esc]`) with semantic theme colors
#[must_use]
pub fn render_modal_footer(
    hints: &[ModalKeyHint],
    inner_width: u16,
    palette: &ThemePalette,
) -> Vec<Line<'static>> {
    let max_w = usize::from(inner_width.max(1));
    let divider = Line::from(Span::styled("─".repeat(max_w), palette.border_unfocused()));
    if hints.is_empty() {
        return vec![divider];
    }

    let mut lines = vec![divider];
    let mut current_spans: Vec<Span<'static>> = Vec::new();
    let mut current_w: usize = 0;

    for &hint in hints {
        let hint_w = hint.display_width();
        let sep_w = if current_spans.is_empty() { 0 } else { 2 };
        if !current_spans.is_empty()
            && current_w.saturating_add(sep_w).saturating_add(hint_w) > max_w
        {
            lines.push(Line::from(std::mem::take(&mut current_spans)));
            current_w = 0;
        }
        if !current_spans.is_empty() {
            current_spans.push(Span::raw("  "));
            current_w = current_w.saturating_add(2);
        }
        let key_style = match hint.kind {
            KeyHintKind::Primary => palette.key_hint_primary_style(),
            KeyHintKind::Destructive => palette.key_hint_destructive_style(),
            KeyHintKind::Cancel => palette.key_hint_cancel_style(),
            KeyHintKind::Navigation => palette.key_hint_nav_style(),
        };
        current_spans.push(Span::styled(format!("[{}]", hint.key), key_style));
        current_spans.push(Span::raw(" "));
        current_spans.push(Span::styled(hint.label, palette.muted()));
        current_w = current_w.saturating_add(hint_w);
    }

    if !current_spans.is_empty() {
        lines.push(Line::from(current_spans));
    }

    lines
}

/// Pure computed modal geometry derived from content dimensions and terminal bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModalDimensions {
    pub rect: Rect,
    pub inner_width: u16,
    pub inner_height: u16,
    pub scrollable: bool,
}

/// Computes how many visual rows a single line of text occupies when wrapped
/// to `max_width` columns (minimum 1 row).
#[must_use]
pub fn wrapped_line_count(text: &str, max_width: u16) -> u16 {
    if max_width == 0 {
        return 1;
    }
    let char_count = text.chars().count();
    if char_count == 0 {
        return 1;
    }
    let width = usize::from(max_width);
    let rows = char_count.div_ceil(width);
    u16::try_from(rows).unwrap_or(u16::MAX).max(1)
}

/// Computes total visual rows for a slice of `Line`s when wrapped to `inner_width`.
#[must_use]
pub fn lines_wrapped_height(lines: &[Line<'_>], inner_width: u16) -> u16 {
    if inner_width == 0 {
        return u16::try_from(lines.len()).unwrap_or(u16::MAX);
    }
    let mut total: u16 = 0;
    for line in lines {
        let line_chars: usize = line
            .spans
            .iter()
            .map(|span| span.content.chars().count())
            .sum();
        let rows = if line_chars == 0 {
            1
        } else {
            let w = usize::from(inner_width);
            u16::try_from(line_chars.div_ceil(w))
                .unwrap_or(u16::MAX)
                .max(1)
        };
        total = total.saturating_add(rows);
    }
    total
}

/// Computes the maximum character width across a slice of `Line`s.
#[must_use]
fn max_line_width(lines: &[Line<'_>]) -> u16 {
    let max_chars = lines
        .iter()
        .map(|line| {
            line.spans
                .iter()
                .map(|span| span.content.chars().count())
                .sum::<usize>()
        })
        .max()
        .unwrap_or(0);
    u16::try_from(max_chars).unwrap_or(u16::MAX)
}

/// Computes a centered, dynamically sized modal `Rect` clamped cleanly to `terminal_area`.
///
/// `content_width` and `content_height` are inner content dimensions (excluding the 2-cell
/// border on each axis).
#[must_use]
pub fn compute_modal_rect(
    title: &str,
    content_width: u16,
    content_height: u16,
    terminal_area: Rect,
) -> ModalDimensions {
    let max_w = if terminal_area.width > 2 {
        terminal_area.width.saturating_sub(2)
    } else {
        terminal_area.width
    };
    let max_h = if terminal_area.height > 2 {
        terminal_area.height.saturating_sub(2)
    } else {
        terminal_area.height
    };

    let title_w = u16::try_from(title.chars().count()).unwrap_or(u16::MAX);
    // +2 for borders, +2 for breathing room around content/title
    let desired_w = content_width
        .max(title_w)
        .saturating_add(4)
        .max(24)
        .min(max_w);
    let desired_h = content_height.saturating_add(2).max(3).min(max_h);

    let x = terminal_area
        .x
        .saturating_add(terminal_area.width.saturating_sub(desired_w) / 2);
    let y = terminal_area
        .y
        .saturating_add(terminal_area.height.saturating_sub(desired_h) / 2);

    let rect = Rect::new(x, y, desired_w, desired_h);
    let inner_width = desired_w.saturating_sub(2);
    let inner_height = desired_h.saturating_sub(2);
    let scrollable = content_height > inner_height;

    ModalDimensions {
        rect,
        inner_width,
        inner_height,
        scrollable,
    }
}

/// Computes `ModalDimensions` for a paragraph-based modal whose lines wrap at the
/// clamped inner width.
#[must_use]
pub(super) fn compute_paragraph_modal_dims(
    title: &str,
    lines: &[Line<'_>],
    terminal_area: Rect,
) -> ModalDimensions {
    let natural_w = max_line_width(lines);
    // First pass: determine clamped inner width
    let probe = compute_modal_rect(title, natural_w, 1, terminal_area);
    let wrapped_h = lines_wrapped_height(lines, probe.inner_width);
    compute_modal_rect(title, natural_w, wrapped_h, terminal_area)
}

#[must_use]
fn compute_paragraph_modal_dims_with_footer(
    title: &str,
    lines: &[Line<'_>],
    footer: Option<&Line<'_>>,
    terminal_area: Rect,
) -> ModalDimensions {
    let footer_w = footer.map_or(0, |f| u16::try_from(f.width()).unwrap_or(u16::MAX));
    let natural_w = max_line_width(lines).max(footer_w);
    let probe = compute_modal_rect(title, natural_w, 1, terminal_area);
    let footer_h = footer.map_or(0, |f| {
        lines_wrapped_height(std::slice::from_ref(f), probe.inner_width)
    });
    let wrapped_h = lines_wrapped_height(lines, probe.inner_width).saturating_add(footer_h);
    compute_modal_rect(title, natural_w, wrapped_h, terminal_area)
}

/// Computes `(modal_outer_rect, modal_selectable_content_rect)` for the currently active modal
/// using the exact same `compute_modal_rect` sizing rules as `modal::render`.
///
/// Returns `None` when `state.modal == ModalState::None`.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn active_modal_geometry(area: Rect, state: &AppState) -> Option<(Rect, Option<Rect>)> {
    match &state.modal {
        ModalState::None => None,
        ModalState::SortPicker { .. } => {
            let title = " Sort Star List ";
            let hints = [
                ModalKeyHint::nav("j/k", "Nav"),
                ModalKeyHint::primary("Enter", "Apply"),
                ModalKeyHint::cancel("Esc", "Cancel"),
            ];
            let longest_item = SortMode::ALL
                .iter()
                .map(|m| m.label().chars().count().saturating_add(4))
                .max()
                .unwrap_or(20);
            let hints_w: usize = hints
                .iter()
                .enumerate()
                .map(|(i, h)| h.display_width().saturating_add(if i == 0 { 0 } else { 2 }))
                .sum();
            let content_w =
                u16::try_from(longest_item.max(hints_w).saturating_add(2)).unwrap_or(u16::MAX);
            let footer_h: u16 = 2;
            let item_rows = u16::try_from(SortMode::ALL.len()).unwrap_or(u16::MAX);
            let dims =
                compute_modal_rect(title, content_w, item_rows.saturating_add(footer_h), area);
            let content_rect = Rect::new(
                dims.rect.x.saturating_add(2),
                dims.rect.y.saturating_add(1),
                dims.rect.width.saturating_sub(4),
                dims.rect.height.saturating_sub(2).saturating_sub(footer_h),
            );
            Some((dims.rect, Some(content_rect)))
        }
        ModalState::ManageLists {
            target_repo_ids,
            entries,
            ..
        } => {
            let title = format!(" Manage Lists ({} repo(s)) ", target_repo_ids.len());
            if entries.is_empty() {
                let dims = compute_modal_rect(&title, 60, 4, area);
                return Some((dims.rect, None));
            }
            let hints = [
                ModalKeyHint::nav("j/k", "Nav"),
                ModalKeyHint::nav("Space", "Toggle"),
                ModalKeyHint::primary("Enter", "Save"),
                ModalKeyHint::cancel("Esc", "Cancel"),
            ];
            let longest_item = entries
                .iter()
                .map(|entry| entry.list_name.chars().count().saturating_add(6))
                .max()
                .unwrap_or(16);
            let hints_w: usize = hints
                .iter()
                .enumerate()
                .map(|(i, h)| h.display_width().saturating_add(if i == 0 { 0 } else { 2 }))
                .sum();
            let content_w =
                u16::try_from(longest_item.max(hints_w).saturating_add(2)).unwrap_or(u16::MAX);
            let footer_h: u16 = 2;
            let item_rows = u16::try_from(entries.len()).unwrap_or(u16::MAX);
            let dims =
                compute_modal_rect(&title, content_w, item_rows.saturating_add(footer_h), area);
            let content_rect = Rect::new(
                dims.rect.x.saturating_add(2),
                dims.rect.y.saturating_add(1),
                dims.rect.width.saturating_sub(4),
                dims.rect.height.saturating_sub(2).saturating_sub(footer_h),
            );
            Some((dims.rect, Some(content_rect)))
        }
        ModalState::ThemePicker { .. } => {
            let title = " Theme Picker ";
            let item_rows = u16::try_from(crate::domain::ThemeFamily::ALL.len()).unwrap_or(8);
            // 2 header lines ("Active preview: ..." + blank) + theme rows + 2 footer lines
            let content_h = item_rows.saturating_add(4);
            let dims = compute_modal_rect(title, 52, content_h, area);
            let content_rect = Rect::new(
                dims.rect.x.saturating_add(2),
                dims.rect.y.saturating_add(3),
                dims.rect.width.saturating_sub(4),
                item_rows.min(dims.rect.height.saturating_sub(5)),
            );
            Some((dims.rect, Some(content_rect)))
        }
        ModalState::Help { .. } => {
            let palette = crate::ui::theme::palette(state.theme);
            let mut lines = help::build_help_lines(&palette);
            lines.push(Line::from(""));
            lines.push(Line::from(""));
            let dims = compute_paragraph_modal_dims(" Help — Keybindings ", &lines, area);
            Some((dims.rect, None))
        }
        ModalState::RepoDetail { .. } => {
            let dims = compute_modal_rect(" Repository Details ", 84, 24, area);
            Some((dims.rect, None))
        }
        ModalState::ListDetail { .. } => {
            let dims = compute_modal_rect(" List Details ", 80, 22, area);
            Some((dims.rect, None))
        }
        ModalState::ListForm { .. } => {
            let dims = compute_modal_rect(" Star List ", 62, 12, area);
            Some((dims.rect, None))
        }
        ModalState::Export { .. } => {
            let dims = compute_modal_rect(" Export ", 62, 11, area);
            Some((dims.rect, None))
        }
        ModalState::AccountAuth { .. } => {
            let dims = compute_modal_rect(" GitHub Authentication ", 66, 12, area);
            Some((dims.rect, None))
        }
        ModalState::ConfirmDeleteList { .. } => {
            let dims = compute_modal_rect(" Confirm Delete ", 60, 8, area);
            Some((dims.rect, None))
        }
        ModalState::ConfirmPush { .. } => {
            let dims = compute_modal_rect(" Confirm Push ", 66, 14, area);
            Some((dims.rect, None))
        }
        ModalState::PushInProgress(_) => {
            let dims = compute_modal_rect(" Pushing Order ", 62, 9, area);
            Some((dims.rect, None))
        }
        ModalState::ConfirmQuit { .. } => {
            let dims = compute_modal_rect(" Confirm Quit ", 60, 9, area);
            Some((dims.rect, None))
        }
    }
}

/// Renders the active modal overlay centered over the TUI, if any.
pub fn render(frame: &mut Frame, state: &AppState, palette: &ThemePalette) {
    match &state.modal {
        ModalState::None => {}
        ModalState::ListForm {
            mode,
            name,
            description,
            is_private,
            focused_field,
            validation_error,
        } => {
            render_list_form_modal(
                frame,
                mode,
                name,
                description,
                *is_private,
                *focused_field,
                validation_error.as_deref(),
                palette,
            );
        }
        ModalState::ListDetail { scroll } => render_list_detail(frame, state, *scroll, palette),
        ModalState::ConfirmDeleteList {
            list_name,
            repo_count,
            ..
        } => render_confirm_delete(frame, list_name, *repo_count, palette),
        ModalState::ManageLists {
            target_repo_ids,
            entries,
            selected,
        } => render_manage_lists(frame, target_repo_ids.len(), entries, *selected, palette),
        ModalState::SortPicker { selected } => render_sort_picker(frame, *selected, palette),
        ModalState::ConfirmPush {
            list_name,
            moves,
            total_api_calls,
            ..
        } => render_confirm_push(
            frame,
            state,
            list_name,
            moves.len(),
            *total_api_calls,
            palette,
        ),
        ModalState::PushInProgress(progress) => {
            render_push_in_progress(frame, state, progress, palette);
        }
        ModalState::ConfirmQuit {
            dirty_count,
            active_sync,
            active_push,
        } => {
            render_confirm_quit(frame, *dirty_count, *active_sync, *active_push, palette);
        }
        ModalState::Export {
            scope,
            format,
            path,
            validation_error,
        } => render_export(
            frame,
            *scope,
            *format,
            path,
            validation_error.as_deref(),
            palette,
        ),
        ModalState::AccountAuth {
            input,
            is_onboarding,
            validating,
            dirty_warning,
            error,
        } => render_account_auth(
            frame,
            state.viewer_login.as_deref(),
            input,
            *is_onboarding,
            *validating,
            *dirty_warning,
            error.as_deref(),
            palette,
        ),
        ModalState::RepoDetail { scroll } => render_repo_detail(frame, state, *scroll, palette),
        ModalState::Help { scroll } => render_help_modal(frame, *scroll, palette),
        ModalState::ThemePicker {
            cursor_family,
            cursor_variant,
            ..
        } => render_theme_picker(frame, *cursor_family, *cursor_variant, palette),
    }
}

/// Renders the centered first-load sync overlay using the shared generic modal frame.
pub fn render_sync_overlay(frame: &mut Frame, state: &AppState, palette: &ThemePalette) {
    let spinner = state.spinner_glyph();
    let summary = state.sync_progress.as_ref().map_or_else(
        || "Connecting to GitHub...".to_owned(),
        crate::domain::SyncProgress::format_summary,
    );
    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            format!(" {spinner} {summary} "),
            palette.loading_style(),
        ))
        .alignment(ratatui::layout::Alignment::Center),
        Line::from(""),
    ];
    let footer = Line::from(Span::styled(
        "Press q or Ctrl+C at any time to quit",
        palette.muted(),
    ))
    .alignment(ratatui::layout::Alignment::Center);
    render_scrollable_modal(
        frame,
        " Syncing with GitHub ",
        lines,
        0,
        Some(footer),
        palette.border_focused(),
        palette,
    );
}

/// Renders a centered, content-fitted modal with rounded borders, safe terminal clamping,
/// optional vertical scrolling with a right-aligned scroll indicator, and an optional pinned footer.
pub(super) fn render_scrollable_modal(
    frame: &mut Frame,
    title: &str,
    lines: Vec<Line<'_>>,
    scroll: u16,
    footer: Option<Line<'_>>,
    border_style: ratatui::style::Style,
    palette: &ThemePalette,
) {
    let dims =
        compute_paragraph_modal_dims_with_footer(title, &lines, footer.as_ref(), frame.area());

    let reserved_footer = u16::from(footer.is_some());
    let body_height = dims.inner_height.saturating_sub(reserved_footer).max(1);
    let total_rows = lines_wrapped_height(&lines, dims.inner_width);
    let max_scroll = total_rows.saturating_sub(body_height);
    let clamped_scroll = scroll.min(max_scroll);

    let mut block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(border_style)
        .padding(ratatui::widgets::Padding::horizontal(1))
        .style(palette.surface_elevated_style());

    if max_scroll > 0 {
        let up = if clamped_scroll > 0 { "↑" } else { " " };
        let down = if clamped_scroll < max_scroll {
            "↓"
        } else {
            " "
        };
        let scroll_cue = format!(
            " {up}{down} {}/{} ",
            clamped_scroll.saturating_add(1),
            max_scroll.saturating_add(1),
        );
        block =
            block.title_top(Line::from(Span::styled(scroll_cue, palette.muted())).right_aligned());
    }

    frame.render_widget(Clear, dims.rect);
    let inner = block.inner(dims.rect);
    frame.render_widget(block, dims.rect);

    if let Some(footer_line) = footer {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(1), Constraint::Length(1)])
            .split(inner);
        let body = Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .scroll((clamped_scroll, 0));
        frame.render_widget(body, chunks[0]);
        frame.render_widget(Paragraph::new(footer_line), chunks[1]);
    } else {
        let body = Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .scroll((clamped_scroll, 0));
        frame.render_widget(body, inner);
    }
}

/// Renders a centered, content-fitted modal with rounded borders, safe terminal clamping,
/// optional vertical scrolling, and a standardized adaptive keycap footer (`─` divider + hints).
pub(super) fn render_scrollable_modal_with_hints(
    frame: &mut Frame,
    title: &str,
    lines: Vec<Line<'_>>,
    scroll: u16,
    hints: &[ModalKeyHint],
    border_style: ratatui::style::Style,
    palette: &ThemePalette,
) {
    let single_line_hints_w: usize = hints
        .iter()
        .enumerate()
        .map(|(i, h)| h.display_width().saturating_add(if i == 0 { 0 } else { 2 }))
        .sum();
    let natural_w =
        max_line_width(&lines).max(u16::try_from(single_line_hints_w).unwrap_or(u16::MAX));
    let probe = compute_modal_rect(title, natural_w, 1, frame.area());
    // Horizontal padding takes 2 cols inside the border
    let footer_inner_w = probe.inner_width.saturating_sub(2).max(1);
    let footer_lines = render_modal_footer(hints, footer_inner_w, palette);
    let footer_h = u16::try_from(footer_lines.len()).unwrap_or(2);
    let body_rows = lines_wrapped_height(&lines, footer_inner_w);
    let dims = compute_modal_rect(
        title,
        natural_w.saturating_add(2),
        body_rows.saturating_add(footer_h),
        frame.area(),
    );

    let body_height = dims.inner_height.saturating_sub(footer_h).max(1);
    let max_scroll = body_rows.saturating_sub(body_height);
    let clamped_scroll = scroll.min(max_scroll);

    let mut block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(border_style)
        .padding(ratatui::widgets::Padding::horizontal(1))
        .style(palette.surface_elevated_style());

    if max_scroll > 0 {
        let up = if clamped_scroll > 0 { "↑" } else { " " };
        let down = if clamped_scroll < max_scroll {
            "↓"
        } else {
            " "
        };
        let scroll_cue = format!(
            " {up}{down} {}/{} ",
            clamped_scroll.saturating_add(1),
            max_scroll.saturating_add(1),
        );
        block =
            block.title_top(Line::from(Span::styled(scroll_cue, palette.muted())).right_aligned());
    }

    frame.render_widget(Clear, dims.rect);
    let inner = block.inner(dims.rect);
    frame.render_widget(block, dims.rect);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(footer_h)])
        .split(inner);
    let body = Paragraph::new(lines)
        .wrap(Wrap { trim: true })
        .scroll((clamped_scroll, 0));
    frame.render_widget(body, chunks[0]);
    frame.render_widget(Paragraph::new(footer_lines), chunks[1]);
}

fn render_confirm_delete(
    frame: &mut Frame,
    list_name: &str,
    repo_count: usize,
    palette: &ThemePalette,
) {
    let lines = vec![
        Line::from(format!(
            "Delete Star List \"{list_name}\" ({repo_count} repo(s))?"
        )),
        Line::from(Span::styled(
            "Repositories will NOT be unstarred.",
            palette.muted(),
        )),
    ];
    let hints = [
        ModalKeyHint::destructive("Enter/y", "Confirm Delete"),
        ModalKeyHint::cancel("Esc/n", "Cancel"),
    ];
    render_scrollable_modal_with_hints(
        frame,
        " Confirm Delete ",
        lines,
        0,
        &hints,
        palette.error_style(),
        palette,
    );
}

fn render_sort_picker(frame: &mut Frame, selected: usize, palette: &ThemePalette) {
    let title = " Sort Star List ";
    let hints = [
        ModalKeyHint::nav("j/k", "Nav"),
        ModalKeyHint::primary("Enter", "Apply"),
        ModalKeyHint::cancel("Esc", "Cancel"),
    ];
    let longest_item = SortMode::ALL
        .iter()
        .map(|m| m.label().chars().count().saturating_add(4))
        .max()
        .unwrap_or(20);
    let hints_w: usize = hints
        .iter()
        .enumerate()
        .map(|(i, h)| h.display_width().saturating_add(if i == 0 { 0 } else { 2 }))
        .sum();
    let content_w = u16::try_from(longest_item.max(hints_w).saturating_add(2)).unwrap_or(u16::MAX);
    let probe = compute_modal_rect(title, content_w, 1, frame.area());
    let footer_lines =
        render_modal_footer(&hints, probe.inner_width.saturating_sub(2).max(1), palette);
    let footer_h = u16::try_from(footer_lines.len()).unwrap_or(2);
    let content_h = u16::try_from(SortMode::ALL.len())
        .unwrap_or(u16::MAX)
        .saturating_add(footer_h);
    let dims = compute_modal_rect(title, content_w, content_h, frame.area());

    frame.render_widget(Clear, dims.rect);
    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(palette.modal_border())
        .padding(ratatui::widgets::Padding::horizontal(1))
        .style(palette.surface_elevated_style());
    let inner = block.inner(dims.rect);
    frame.render_widget(block, dims.rect);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(footer_h)])
        .split(inner);

    let items: Vec<ListItem> = SortMode::ALL
        .iter()
        .map(|m| ListItem::new(Line::from(m.label())))
        .collect();
    let mut list_state = ListState::default();
    list_state.select(Some(selected));
    let list = List::new(items)
        .highlight_style(palette.highlight_focused())
        .highlight_symbol("▸ ");
    frame.render_stateful_widget(list, chunks[0], &mut list_state);
    frame.render_widget(Paragraph::new(footer_lines), chunks[1]);
}

fn render_confirm_push(
    frame: &mut Frame,
    state: &AppState,
    list_name: &str,
    moves_len: usize,
    total_api_calls: usize,
    palette: &ThemePalette,
) {
    let rate_line = match &state.rate_limit {
        Some(rl) if total_api_calls >= rl.remaining as usize => Line::from(Span::styled(
            format!(
                "WARNING: {total_api_calls} calls >= remaining rate limit ({})",
                rl.remaining
            ),
            palette.error_style(),
        )),
        Some(rl) => Line::from(Span::styled(
            format!("Rate limit remaining: {}/{}", rl.remaining, rl.limit),
            palette.muted(),
        )),
        None => Line::from(Span::styled(
            "Rate limit remaining: unknown",
            palette.muted(),
        )),
    };
    let lines = vec![
        Line::from(format!("Push new order for [{list_name}] to GitHub.com?")),
        Line::from(format!(
            "{moves_len} repo(s) to move = {total_api_calls} API calls"
        )),
        rate_line,
    ];
    let hints = [
        ModalKeyHint::primary("Enter/y", "Confirm Push"),
        ModalKeyHint::cancel("Esc/n", "Cancel"),
    ];
    render_scrollable_modal_with_hints(
        frame,
        " Confirm Push Order ",
        lines,
        0,
        &hints,
        palette.modal_border(),
        palette,
    );
}

fn render_push_in_progress(
    frame: &mut Frame,
    state: &AppState,
    progress: &crate::app::PushProgress,
    palette: &ThemePalette,
) {
    let title = format!(
        " {} Pushing [{}] ",
        state.spinner_glyph(),
        progress.list_name
    );
    let info_text = format!(
        "Moving ({}/{}): {}",
        progress.completed, progress.total, progress.current_repo
    );
    let hints = [ModalKeyHint::destructive("Ctrl+C", "Force Quit")];
    let info_w = u16::try_from(info_text.chars().count()).unwrap_or(u16::MAX);
    let probe = compute_modal_rect(&title, info_w.saturating_add(2), 7, frame.area());
    let footer_lines =
        render_modal_footer(&hints, probe.inner_width.saturating_sub(2).max(1), palette);
    let footer_h = u16::try_from(footer_lines.len()).unwrap_or(2);
    let info_rows = wrapped_line_count(&info_text, probe.inner_width.saturating_sub(2).max(1));
    let dims = compute_modal_rect(
        &title,
        info_w.saturating_add(2),
        info_rows.saturating_add(3).saturating_add(footer_h),
        frame.area(),
    );

    frame.render_widget(Clear, dims.rect);
    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(palette.loading_style())
        .padding(ratatui::widgets::Padding::horizontal(1))
        .style(palette.surface_elevated_style());
    let inner = block.inner(dims.rect);
    frame.render_widget(block, dims.rect);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(1),
            Constraint::Length(3),
            Constraint::Length(footer_h),
        ])
        .split(inner);

    let info = Paragraph::new(info_text).wrap(Wrap { trim: true });
    frame.render_widget(info, chunks[0]);

    #[allow(clippy::cast_precision_loss)]
    let ratio = if progress.total == 0 {
        1.0
    } else {
        (progress.completed as f64 / progress.total as f64).clamp(0.0, 1.0)
    };
    let gauge = Gauge::default()
        .gauge_style(palette.loading_style())
        .ratio(ratio)
        .label(format!("{}/{}", progress.completed, progress.total));
    frame.render_widget(gauge, chunks[1]);
    frame.render_widget(Paragraph::new(footer_lines), chunks[2]);
}

fn render_confirm_quit(
    frame: &mut Frame,
    dirty_count: usize,
    active_sync: bool,
    active_push: bool,
    palette: &ThemePalette,
) {
    let mut lines = Vec::new();
    if dirty_count > 0 {
        lines.push(Line::from(format!(
            "You have {dirty_count} Star List(s) with unpushed local order."
        )));
    }
    if active_push {
        lines.push(Line::from(Span::styled(
            "A list reorder push to GitHub.com is currently in progress.",
            palette.error_style(),
        )));
    }
    if active_sync {
        lines.push(Line::from(Span::styled(
            "A background sync with GitHub.com is currently in progress.",
            palette.loading_style(),
        )));
    }
    let subtitle = match (dirty_count > 0, active_sync || active_push) {
        (true, true) => "Quitting discards changes and stops ops.",
        (true, false) => "Quitting now will discard unsaved changes.",
        (false, _) => "Quitting now will stop active operations.",
    };
    lines.push(Line::from(Span::styled(subtitle, palette.muted())));
    let hints = [
        ModalKeyHint::destructive("Enter/y/q", "Quit"),
        ModalKeyHint::cancel("Esc/n", "Stay"),
    ];
    render_scrollable_modal_with_hints(
        frame,
        " Confirm Quit ",
        lines,
        0,
        &hints,
        palette.error_style(),
        palette,
    );
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::*;
    use crate::app::TriState;
    use crate::app::{ListCheckbox, PushProgress};
    use crate::domain::{RateLimit, Repository, StarList};

    fn buffer_text(terminal: &Terminal<TestBackend>) -> String {
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect()
    }

    #[test]
    fn compute_modal_rect_clamps_to_terminal_bounds_and_marks_scrollable() {
        let small = Rect::new(0, 0, 60, 16);
        let dims = compute_modal_rect(" Help ", 100, 30, small);
        assert!(dims.rect.width <= 58);
        assert!(dims.rect.height <= 14);
        assert!(dims.scrollable);

        let large = Rect::new(0, 0, 160, 50);
        let snug = compute_modal_rect(" Short ", 30, 4, large);
        assert_eq!(snug.rect.height, 6);
        assert!(!snug.scrollable);
    }

    #[test]
    fn wrapped_line_count_handles_zero_and_long_lines() {
        assert_eq!(wrapped_line_count("", 20), 1);
        assert_eq!(wrapped_line_count("hello", 0), 1);
        assert_eq!(wrapped_line_count("1234567890", 5), 2);
        assert_eq!(wrapped_line_count("12345678901", 5), 3);
    }

    #[test]
    fn repo_detail_modal_renders_all_metadata_fields() {
        let mut state = AppState::new();
        state.lists.push(StarList {
            id: "L1".to_owned(),
            name: "Rust".to_owned(),
            description: None,
            is_private: false,
            repo_ids: vec!["R1".to_owned()],
        });
        state.repos.push(Repository {
            id: "R1".to_owned(),
            name_with_owner: "ratatui/ratatui".to_owned(),
            description: Some("A Rust crate for cooking up terminal user interfaces.".to_owned()),
            url: "https://github.com/ratatui/ratatui".to_owned(),
            stargazer_count: 12345,
            primary_language: Some("Rust".to_owned()),
            topics: vec!["tui".to_owned(), "terminal".to_owned()],
            updated_at: "2026-12-21T00:00:00Z".to_owned(),
            starred_at: "2026-12-20T00:00:00Z".to_owned(),
            list_ids: vec!["L1".to_owned()],
        });
        state.modal = ModalState::RepoDetail { scroll: 0 };

        let backend = TestBackend::new(90, 26);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal
            .draw(|f| render(f, &state, &crate::ui::theme::palette(state.theme)))
            .expect("draw");
        let text = buffer_text(&terminal);

        assert!(text.contains("Repository Details"));
        assert!(text.contains("ratatui/ratatui"));
        assert!(text.contains("12345"));
        assert!(text.contains("Rust"));
        assert!(text.contains("Topics:"));
        assert!(text.contains("tui"));
        assert!(text.contains("terminal"));
        assert!(text.contains("https://github.com/ratatui/ratatui"));
        assert!(!text.contains("[-/+]"));
    }

    #[test]
    fn repo_detail_modal_omits_topics_when_empty() {
        let mut state = AppState::new();
        state.repos.push(Repository {
            id: "R1".to_owned(),
            name_with_owner: "owner/no-topics".to_owned(),
            description: Some("A repo without topics.".to_owned()),
            url: "https://github.com/owner/no-topics".to_owned(),
            stargazer_count: 5,
            primary_language: None,
            topics: Vec::new(),
            updated_at: "2026-12-21T00:00:00Z".to_owned(),
            starred_at: "2026-12-20T00:00:00Z".to_owned(),
            list_ids: Vec::new(),
        });
        state.modal = ModalState::RepoDetail { scroll: 0 };

        let backend = TestBackend::new(90, 26);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal
            .draw(|f| render(f, &state, &crate::ui::theme::palette(state.theme)))
            .expect("draw");
        let text = buffer_text(&terminal);

        assert!(text.contains("owner/no-topics"));
        assert!(!text.contains("Topics:"));
    }

    #[test]
    fn list_detail_modal_renders_star_list_and_all_starred() {
        let mut state = AppState::new();
        state.lists.push(StarList {
            id: "L1".to_owned(),
            name: "Rust TUI".to_owned(),
            description: Some("Terminal UI crates in Rust".to_owned()),
            is_private: true,
            repo_ids: vec!["R1".to_owned()],
        });
        state.repos.push(Repository {
            id: "R1".to_owned(),
            name_with_owner: "ratatui/ratatui".to_owned(),
            description: None,
            url: "https://github.com/ratatui/ratatui".to_owned(),
            stargazer_count: 10,
            primary_language: None,
            topics: Vec::new(),
            updated_at: String::new(),
            starred_at: String::new(),
            list_ids: vec!["L1".to_owned()],
        });

        // Virtual All Starred (sidebar index 0)
        state.selected_sidebar = 0;
        state.modal = ModalState::ListDetail { scroll: 0 };
        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal
            .draw(|f| render(f, &state, &crate::ui::theme::palette(state.theme)))
            .expect("draw");
        let text = buffer_text(&terminal);
        assert!(text.contains("List Details"));
        assert!(text.contains("All Starred"));
        assert!(text.contains("All your starred GitHub repositories"));
        assert!(text.contains("Repos: 1"));

        // User Star List (sidebar index 2)
        state.selected_sidebar = 2;
        terminal
            .draw(|f| render(f, &state, &crate::ui::theme::palette(state.theme)))
            .expect("draw");
        let text = buffer_text(&terminal);
        assert!(text.contains("Rust TUI"));
        assert!(text.contains("Terminal UI crates in Rust"));
        assert!(text.contains("Private"));
    }

    #[test]
    fn unified_list_form_renders_create_and_edit_modes() {
        let mut state = AppState::new();
        state.modal = ModalState::ListForm {
            mode: crate::app::ListFormMode::Create,
            name: "Tools".to_owned(),
            description: "Handy CLI".to_owned(),
            is_private: false,
            focused_field: crate::app::ListFormField::Name,
            validation_error: None,
        };
        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal
            .draw(|f| render(f, &state, &crate::ui::theme::palette(state.theme)))
            .expect("draw");
        let text = buffer_text(&terminal);
        assert!(text.contains("Create Star List"));
        assert!(text.contains("Tools"));
        assert!(text.contains("Handy CLI"));
        assert!(text.contains("[ ] Public"));
    }

    #[test]
    fn manage_lists_modal_handles_empty_short_and_overflowing_lists() {
        // 0 lists
        let mut state = AppState::new();
        state.modal = ModalState::ManageLists {
            target_repo_ids: vec!["R1".to_owned()],
            entries: Vec::new(),
            selected: 0,
        };
        let backend = TestBackend::new(60, 16);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal
            .draw(|f| render(f, &state, &crate::ui::theme::palette(state.theme)))
            .expect("draw");
        assert!(buffer_text(&terminal).contains("No Star Lists yet"));

        // 30 lists on 60x16 terminal
        let entries: Vec<ListCheckbox> = (0..30)
            .map(|i| ListCheckbox {
                list_id: format!("L{i}"),
                list_name: format!("Star List Number {i}"),
                state: TriState::Unchecked,
            })
            .collect();
        state.modal = ModalState::ManageLists {
            target_repo_ids: vec!["R1".to_owned()],
            entries,
            selected: 25,
        };
        terminal
            .draw(|f| render(f, &state, &crate::ui::theme::palette(state.theme)))
            .expect("draw");
        let text = buffer_text(&terminal);
        assert!(text.contains("Star List Number 25"));
        assert!(text.contains("Save"));
    }

    #[test]
    fn help_modal_alignment_title_and_sidebar_wording() {
        let palette = crate::ui::theme::palette(crate::domain::ThemeId::default());
        let lines = help::build_help_lines(&palette);
        let mut description_cols = Vec::new();
        let mut full_text = String::new();

        for line in &lines {
            let row_text: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
            full_text.push_str(&row_text);
            full_text.push('\n');

            if line.spans.len() == 4 {
                let prefix_width =
                    line.spans[0].width() + line.spans[1].width() + line.spans[2].width();
                assert!(
                    line.spans[2].width() >= 2,
                    "expected >= 2 spaces gutter for row {row_text:?}"
                );
                description_cols.push(prefix_width);
            }
        }

        assert_ne!(description_cols, [] as [usize; 0]);
        let expected_col = description_cols[0];
        assert!(
            description_cols.iter().all(|&col| col == expected_col),
            "all Help modal descriptions must align at column {expected_col}, got {description_cols:?}"
        );

        let max_row_width = lines.iter().skip(2).map(Line::width).max().unwrap_or(0);
        assert!(
            lines[0].width() <= max_row_width,
            "intro note width ({}) must not exceed content width ({max_row_width})",
            lines[0].width()
        );

        for title in [
            "▸ Navigation",
            "▸ Mouse",
            "▸ Star Lists",
            "▸ Sort & Order",
            "▸ Utilities",
        ] {
            assert!(full_text.contains(title), "missing section {title}");
        }
        assert!(full_text.contains("Single-letter shortcuts are case-insensitive."));
        assert!(full_text.contains("[ / ] · { / } · |"));
        assert!(full_text.contains("j/k, ↑/↓"));
        assert!(full_text.contains("Tab, h/l, ←/→"));
        assert!(full_text.contains("Reset order"));
        assert!(!full_text.contains("Sorting & Order"));

        let mut state = AppState::new();
        state.modal = ModalState::Help { scroll: 0 };
        for (w, h) in [(60, 20), (80, 20), (80, 24), (140, 40)] {
            let backend = TestBackend::new(w, h);
            let mut terminal = Terminal::new(backend).expect("test backend");
            terminal
                .draw(|f| render(f, &state, &crate::ui::theme::palette(state.theme)))
                .expect("draw");
            let text = buffer_text(&terminal);
            assert!(text.contains(" Help "));
            assert!(!text.contains("gh-starry"));
            assert!(
                active_modal_geometry(Rect::new(0, 0, w, h), &state).is_some(),
                "expected hit rect for Help modal at {w}x{h}"
            );
        }
    }

    #[test]
    fn confirm_push_and_help_and_push_progress_render_cleanly_across_sizes() {
        let mut state = AppState::new();
        state.rate_limit = Some(RateLimit {
            limit: 5000,
            remaining: 5,
            reset_at: "2026-12-21T12:00:00Z".to_owned(),
        });
        state.modal = ModalState::ConfirmPush {
            list_id: "L1".to_owned(),
            list_name: "Very Long Star List Name For Dynamic Wrapping".to_owned(),
            moves: vec!["R1".to_owned(), "R2".to_owned(), "R3".to_owned()],
            total_api_calls: 6,
        };

        for (w, h) in [(60, 16), (100, 30), (160, 50)] {
            let backend = TestBackend::new(w, h);
            let mut terminal = Terminal::new(backend).expect("test backend");
            terminal
                .draw(|f| render(f, &state, &crate::ui::theme::palette(state.theme)))
                .expect("draw");
            let text = buffer_text(&terminal);
            assert!(text.contains("WARNING"));
            assert!(text.contains("Confirm Push"));
        }

        state.modal = ModalState::Help { scroll: 6 };
        let backend = TestBackend::new(60, 16);
        let mut terminal = Terminal::new(backend).expect("test backend");
        terminal
            .draw(|f| render(f, &state, &crate::ui::theme::palette(state.theme)))
            .expect("draw");
        let help_text = buffer_text(&terminal);
        assert!(help_text.contains("Scroll"));
        assert!(!help_text.contains("gh-starry"));

        state.modal = ModalState::PushInProgress(PushProgress {
            list_id: "L1".to_owned(),
            list_name: "Rust".to_owned(),
            completed: 1,
            total: 3,
            current_repo: "ratatui/ratatui".to_owned(),
        });
        terminal
            .draw(|f| render(f, &state, &crate::ui::theme::palette(state.theme)))
            .expect("draw");
        assert!(buffer_text(&terminal).contains("ratatui/ratatui"));
    }

    #[test]
    fn list_detail_modal_handles_virtual_view_and_long_description() {
        let mut state = AppState::new();
        state.selected_sidebar = 0; // "All Starred" virtual view
        state.modal = ModalState::ListDetail { scroll: 0 };

        let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("terminal");
        terminal
            .draw(|f| render(f, &state, &crate::ui::theme::palette(state.theme)))
            .expect("draw");
        let text = buffer_text(&terminal);
        assert!(text.contains("All Starred"));

        // Long description with non-zero scroll should never panic even on compact terminals
        state.modal = ModalState::ListDetail { scroll: 99 };
        let mut compact = Terminal::new(TestBackend::new(40, 12)).expect("compact");
        compact
            .draw(|f| render(f, &state, &crate::ui::theme::palette(state.theme)))
            .expect("draw compact");
    }

    #[test]
    fn scrollable_modals_clamp_gracefully_on_tiny_terminals() {
        let mut state = AppState::new();
        state.repos.push(Repository {
            id: "R1".to_owned(),
            name_with_owner: "owner/compact-test".to_owned(),
            description: Some("A long description for compact terminal testing.".to_owned()),
            url: "https://github.com/owner/compact-test".to_owned(),
            stargazer_count: 1,
            primary_language: Some("Rust".to_owned()),
            topics: vec!["tui".to_owned()],
            updated_at: "2026-12-21T00:00:00Z".to_owned(),
            starred_at: "2026-12-20T00:00:00Z".to_owned(),
            list_ids: Vec::new(),
        });
        for modal in [
            ModalState::RepoDetail { scroll: 5 },
            ModalState::ListDetail { scroll: 5 },
            ModalState::Help { scroll: 5 },
            ModalState::ConfirmQuit {
                dirty_count: 1,
                active_sync: false,
                active_push: false,
            },
        ] {
            state.modal = modal;
            for (w, h) in [(10, 6), (20, 8), (40, 12), (120, 40)] {
                let mut terminal = Terminal::new(TestBackend::new(w, h)).expect("test backend");
                terminal
                    .draw(|f| render(f, &state, &crate::ui::theme::palette(state.theme)))
                    .expect("draw");
            }
        }
    }

    #[test]
    fn modal_footer_renders_divider_single_line_and_wraps_when_narrow() {
        let palette = crate::ui::theme::palette(crate::domain::ThemeId::default());
        let hints = [
            ModalKeyHint::primary("Enter", "Confirm"),
            ModalKeyHint::destructive("q/Ctrl+C", "Force Quit"),
            ModalKeyHint::cancel("Esc", "Cancel"),
        ];

        // Wide: divider + 1 single line of hints
        let wide = render_modal_footer(&hints, 80, &palette);
        assert_eq!(wide.len(), 2);
        assert!(wide[0].to_string().contains('─'));

        // Narrow: divider + wrapped multi-line hints
        let narrow = render_modal_footer(&hints, 24, &palette);
        assert!(narrow.len() >= 3);
        assert!(narrow[0].to_string().contains('─'));
    }
}

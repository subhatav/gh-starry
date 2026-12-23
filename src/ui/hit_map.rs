use ratatui::layout::{Constraint, Direction, Layout, Rect};

use crate::app::{AppState, ModalState};
use crate::ui::{
    MIN_REPOS_COLS, MIN_TERMINAL_HEIGHT, MIN_TERMINAL_WIDTH, MIN_WORKSPACE_HEIGHT,
    compute_detail_pane_height, compute_sidebar_width, modal,
};

/// Semantic UI target resolved from a terminal `(column, row)` coordinate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseTarget {
    ViewsRow(usize),
    ListsRow(usize),
    ListsPane,
    ReposRow(usize),
    ReposPane,
    DetailPane,
    ModalItem(usize),
    ModalBody,
    ModalBackdrop,
    None,
}

/// Pure, deterministic layout hit regions computed from `(Rect, &AppState)` using the
/// exact same geometry as `ui::render()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutHitMap {
    pub too_small: bool,
    pub views_area: Rect,
    pub lists_area: Rect,
    pub lists_content: Rect,
    pub repos_area: Rect,
    pub repos_content: Rect,
    pub detail_area: Rect,
    pub modal_area: Option<Rect>,
    pub modal_content: Option<Rect>,
}

impl LayoutHitMap {
    /// Computes all interactive screen rectangles for `area` and `state`.
    #[must_use]
    pub fn compute(area: Rect, state: &AppState) -> Self {
        let initial_sync_loading =
            state.sync_status == crate::app::SyncStatus::Loading && !state.has_synced_once;
        if area.width < MIN_TERMINAL_WIDTH
            || area.height < MIN_TERMINAL_HEIGHT
            || initial_sync_loading
        {
            return Self {
                too_small: true,
                views_area: Rect::default(),
                lists_area: Rect::default(),
                lists_content: Rect::default(),
                repos_area: Rect::default(),
                repos_content: Rect::default(),
                detail_area: Rect::default(),
                modal_area: None,
                modal_content: None,
            };
        }

        let detail_h = compute_detail_pane_height(area.height, state.detail_pane_height);
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Min(MIN_WORKSPACE_HEIGHT),
                Constraint::Length(detail_h.saturating_add(1)),
            ])
            .split(area);

        let sidebar_w = compute_sidebar_width(vertical[1].width, state.sidebar_width_pct);
        let horizontal = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Length(sidebar_w),
                Constraint::Min(MIN_REPOS_COLS),
            ])
            .split(vertical[1]);

        let sidebar_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(4), Constraint::Min(3)])
            .split(horizontal[0]);

        let views_area = inner_rect(sidebar_chunks[0], 1, 1);
        let lists_area = sidebar_chunks[1];
        let lists_content = inner_rect(lists_area, 1, 1);

        let repos_area = horizontal[1];
        // Repos table has 1-row border on top + 1-row table header before data rows.
        let repos_content = Rect::new(
            repos_area.x.saturating_add(1),
            repos_area.y.saturating_add(2),
            repos_area.width.saturating_sub(2),
            repos_area.height.saturating_sub(3),
        );

        let detail_area = vertical[2];

        let (modal_area, modal_content) = if matches!(state.modal, ModalState::None) {
            (None, None)
        } else if let Some((outer, inner)) = modal::active_modal_geometry(area, state) {
            (Some(outer), inner)
        } else {
            (None, None)
        };

        Self {
            too_small: false,
            views_area,
            lists_area,
            lists_content,
            repos_area,
            repos_content,
            detail_area,
            modal_area,
            modal_content,
        }
    }

    /// Resolves `(column, row)` to a `MouseTarget`, enforcing strict modal isolation.
    #[must_use]
    pub fn hit_test(&self, column: u16, row: u16) -> MouseTarget {
        if self.too_small {
            return MouseTarget::None;
        }

        if let Some(modal_rect) = self.modal_area {
            if !contains(modal_rect, column, row) {
                return MouseTarget::ModalBackdrop;
            }
            if let Some(content_rect) = self.modal_content
                && contains(content_rect, column, row)
            {
                return MouseTarget::ModalItem(usize::from(row.saturating_sub(content_rect.y)));
            }
            return MouseTarget::ModalBody;
        }

        if contains(self.views_area, column, row) {
            let idx = usize::from(row.saturating_sub(self.views_area.y));
            if idx < 2 {
                return MouseTarget::ViewsRow(idx);
            }
            return MouseTarget::ListsPane;
        }

        if contains(self.lists_content, column, row) {
            return MouseTarget::ListsRow(usize::from(row.saturating_sub(self.lists_content.y)));
        }

        if contains(self.lists_area, column, row) {
            return MouseTarget::ListsPane;
        }

        if contains(self.repos_content, column, row) {
            return MouseTarget::ReposRow(usize::from(row.saturating_sub(self.repos_content.y)));
        }

        if contains(self.repos_area, column, row) {
            return MouseTarget::ReposPane;
        }

        if contains(self.detail_area, column, row) {
            return MouseTarget::DetailPane;
        }

        MouseTarget::None
    }
}

#[must_use]
const fn inner_rect(rect: Rect, margin_x: u16, margin_y: u16) -> Rect {
    Rect::new(
        rect.x.saturating_add(margin_x),
        rect.y.saturating_add(margin_y),
        rect.width.saturating_sub(margin_x.saturating_mul(2)),
        rect.height.saturating_sub(margin_y.saturating_mul(2)),
    )
}

#[must_use]
const fn contains(rect: Rect, column: u16, row: u16) -> bool {
    rect.width > 0
        && rect.height > 0
        && column >= rect.x
        && column < rect.x.saturating_add(rect.width)
        && row >= rect.y
        && row < rect.y.saturating_add(rect.height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn too_small_terminal_returns_none_for_all_hits() {
        let state = AppState::new();
        let hit_map = LayoutHitMap::compute(Rect::new(0, 0, 50, 12), &state);
        assert!(hit_map.too_small);
        assert_eq!(hit_map.hit_test(10, 5), MouseTarget::None);
    }

    #[test]
    fn wide_layout_maps_views_lists_repos_and_detail_panes() {
        let state = AppState::new();
        let hit_map = LayoutHitMap::compute(Rect::new(0, 0, 120, 30), &state);
        assert!(!hit_map.too_small);

        // Header row (y = 0) is non-interactive
        assert_eq!(hit_map.hit_test(10, 0), MouseTarget::None);

        // Views rows
        assert_eq!(
            hit_map.hit_test(hit_map.views_area.x, hit_map.views_area.y),
            MouseTarget::ViewsRow(0)
        );
        assert_eq!(
            hit_map.hit_test(hit_map.views_area.x, hit_map.views_area.y + 1),
            MouseTarget::ViewsRow(1)
        );

        // Lists content row 0
        assert_eq!(
            hit_map.hit_test(hit_map.lists_content.x, hit_map.lists_content.y),
            MouseTarget::ListsRow(0)
        );

        // Repos content row 2
        assert_eq!(
            hit_map.hit_test(hit_map.repos_content.x, hit_map.repos_content.y + 2),
            MouseTarget::ReposRow(2)
        );

        // Detail pane
        assert_eq!(
            hit_map.hit_test(hit_map.detail_area.x + 1, hit_map.detail_area.y + 1),
            MouseTarget::DetailPane
        );

        // Out-of-bounds coordinates
        assert_eq!(hit_map.hit_test(200, 100), MouseTarget::None);
    }

    #[test]
    fn active_modal_isolates_workspace_and_identifies_backdrop_and_items() {
        let mut state = AppState::new();
        state.modal = ModalState::SortPicker { selected: 0 };
        let hit_map = LayoutHitMap::compute(Rect::new(0, 0, 100, 30), &state);

        // Top-left corner is outside modal -> ModalBackdrop (never ViewsRow)
        assert_eq!(hit_map.hit_test(1, 2), MouseTarget::ModalBackdrop);

        // Inside modal content -> ModalItem(0)
        assert!(hit_map.modal_content.is_some());
        if let Some(content) = hit_map.modal_content {
            assert_eq!(
                hit_map.hit_test(content.x, content.y),
                MouseTarget::ModalItem(0)
            );
        }
    }

    #[test]
    fn help_modal_edges_stay_inside_modal_body_and_outside_is_backdrop() {
        let mut state = AppState::new();
        state.modal = ModalState::Help { scroll: 0 };
        let hit_map = LayoutHitMap::compute(Rect::new(0, 0, 120, 40), &state);
        assert!(hit_map.modal_area.is_some());
        if let Some(modal) = hit_map.modal_area {
            // Left and right inner edges must be ModalBody (never ModalBackdrop)
            assert_eq!(hit_map.hit_test(modal.x, modal.y), MouseTarget::ModalBody);
            assert_eq!(
                hit_map.hit_test(modal.x + modal.width - 1, modal.y + modal.height - 1),
                MouseTarget::ModalBody
            );
            // 1 column strictly outside left/right edges must be ModalBackdrop
            assert_eq!(
                hit_map.hit_test(modal.x.saturating_sub(1), modal.y),
                MouseTarget::ModalBackdrop
            );
            assert_eq!(
                hit_map.hit_test(modal.x + modal.width, modal.y),
                MouseTarget::ModalBackdrop
            );
        }
    }
}

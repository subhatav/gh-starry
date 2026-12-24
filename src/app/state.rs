use std::collections::{HashMap, HashSet};

use crate::domain::{
    ListOrderState, RateLimit, Repository, StarList, SyncProgress, ThemeFamily, ThemeId,
    ThemeVariant, matches_filter,
};
use crate::export::{ExportFormat, ExportScope};

/// 10-frame Braille spinner used during initial sync and manual refresh.
pub const SPINNER_FRAMES: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

/// Default left sidebar width as a percentage of terminal width.
pub const DEFAULT_SIDEBAR_PCT: u16 = 30;
/// Minimum left sidebar width percentage.
pub const MIN_SIDEBAR_PCT: u16 = 20;
/// Maximum left sidebar width percentage.
pub const MAX_SIDEBAR_PCT: u16 = 45;
/// Interactive `[` / `]` resize step in percentage points.
pub const SIDEBAR_RESIZE_STEP: u16 = 2;

/// Default bottom Repo Details Pane height in rows (including borders).
pub const DEFAULT_DETAIL_PANE_HEIGHT: u16 = 5;
/// Minimum bottom Repo Details Pane height in rows (including borders).
pub const MIN_DETAIL_PANE_HEIGHT: u16 = 4;
/// Interactive `{` / `}` resize step in rows for the bottom Repo Details Pane.
pub const DETAIL_PANE_RESIZE_STEP: u16 = 1;

/// Active pane focus in the 2-pane TUI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PaneFocus {
    #[default]
    Lists,
    Repos,
}

/// Selectable entry in the left sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarEntry {
    AllStars,
    Uncategorized,
    List(usize),
}

/// Current network synchronization state.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum SyncStatus {
    #[default]
    Idle,
    Loading,
    Error(String),
}

/// Severity/kind of a transient toast notification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

/// Default TTL in ticks (~3s at 200ms idle cadence) for Info/Success toasts.
pub const DEFAULT_TOAST_TTL_TICKS: u8 = 15;
/// Default TTL in ticks (~5s at 200ms idle cadence) for Error toasts.
pub const DEFAULT_ERROR_TOAST_TTL_TICKS: u8 = 25;

/// Transient notification rendered in the status/footer area.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Toast {
    pub kind: ToastKind,
    pub message: String,
    pub remaining_ticks: u8,
}

fn normalize_status_message(message: impl Into<String>) -> String {
    let raw = message.into();
    let trimmed = raw.trim();
    if trimmed.ends_with("...") {
        trimmed.to_owned()
    } else {
        trimmed.trim_end_matches('.').to_owned()
    }
}

impl Toast {
    #[must_use]
    pub fn info(message: impl Into<String>) -> Self {
        Self {
            kind: ToastKind::Info,
            message: normalize_status_message(message),
            remaining_ticks: DEFAULT_TOAST_TTL_TICKS,
        }
    }

    #[must_use]
    pub fn success(message: impl Into<String>) -> Self {
        Self {
            kind: ToastKind::Success,
            message: normalize_status_message(message),
            remaining_ticks: DEFAULT_TOAST_TTL_TICKS,
        }
    }

    #[must_use]
    pub fn error(message: impl Into<String>) -> Self {
        Self {
            kind: ToastKind::Error,
            message: normalize_status_message(message),
            remaining_ticks: DEFAULT_ERROR_TOAST_TTL_TICKS,
        }
    }

    /// Advances the toast TTL by one tick; returns `true` while still active.
    pub const fn tick(&mut self) -> bool {
        self.remaining_ticks = self.remaining_ticks.saturating_sub(1);
        self.remaining_ticks > 0
    }
}

/// Tri-state checkbox for single-repo or batch Star List membership management.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriState {
    Checked,
    Indeterminate,
    Unchecked,
}

impl TriState {
    /// Cycles checkbox state on `Space`:
    /// `Indeterminate -> Checked`, `Checked -> Unchecked`, `Unchecked -> Checked`.
    #[must_use]
    pub const fn toggled(self) -> Self {
        match self {
            Self::Checked => Self::Unchecked,
            Self::Indeterminate | Self::Unchecked => Self::Checked,
        }
    }
}

/// One Star List row inside the `ManageLists` modal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListCheckbox {
    pub list_id: String,
    pub list_name: String,
    pub state: TriState,
}

/// Live progress snapshot while pushing a reordered Star List to GitHub.com.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushProgress {
    pub list_id: String,
    pub list_name: String,
    pub completed: usize,
    pub total: usize,
    pub current_repo: String,
}

/// Mode for the unified Star List Create/Edit form modal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListFormMode {
    Create,
    Edit {
        list_id: String,
        original_name: String,
        original_description: String,
        original_is_private: bool,
    },
}

/// Active focused field inside `ModalState::ListForm`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ListFormField {
    #[default]
    Name,
    Description,
    Privacy,
}

impl ListFormField {
    /// Advances focus to the next field in the Star List form modal.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Name => Self::Description,
            Self::Description => Self::Privacy,
            Self::Privacy => Self::Name,
        }
    }

    /// Moves focus to the previous field in the Star List form modal.
    #[must_use]
    pub const fn prev(self) -> Self {
        match self {
            Self::Name => Self::Privacy,
            Self::Description => Self::Name,
            Self::Privacy => Self::Description,
        }
    }
}

/// Active modal overlay in `AppState`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ModalState {
    #[default]
    None,
    ListForm {
        mode: ListFormMode,
        name: String,
        description: String,
        is_private: bool,
        focused_field: ListFormField,
        validation_error: Option<String>,
    },
    ListDetail {
        scroll: u16,
    },
    ConfirmDeleteList {
        list_id: String,
        list_name: String,
        repo_count: usize,
    },
    ManageLists {
        target_repo_ids: Vec<String>,
        entries: Vec<ListCheckbox>,
        selected: usize,
    },
    SortPicker {
        selected: usize,
    },
    ConfirmPush {
        list_id: String,
        list_name: String,
        moves: Vec<String>,
        total_api_calls: usize,
    },
    PushInProgress(PushProgress),
    ConfirmQuit {
        dirty_count: usize,
        active_sync: bool,
        active_push: bool,
    },
    Export {
        scope: ExportScope,
        format: ExportFormat,
        path: String,
        validation_error: Option<String>,
    },
    AccountAuth {
        input: String,
        is_onboarding: bool,
        validating: bool,
        dirty_warning: Option<usize>,
        error: Option<String>,
    },
    RepoDetail {
        scroll: u16,
    },
    Help {
        scroll: u16,
    },
    ThemePicker {
        previous: ThemeId,
        cursor_family: ThemeFamily,
        cursor_variant: ThemeVariant,
    },
}

/// Pure, lightweight animation state driven by `Action::Tick` regardless of open modals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AnimationState {
    pub tick: u64,
    pub action_pulse_ticks: u8,
    pub active_action_label: Option<&'static str>,
}

impl AnimationState {
    /// Starts or refreshes a brief active-cadence pulse for user action feedback.
    pub fn trigger_pulse(&mut self, label: &'static str, ticks: u8) {
        self.action_pulse_ticks = ticks;
        self.active_action_label = Some(label);
    }

    /// Advances the animation frame counter and decays any active action pulse.
    pub fn advance(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        if self.action_pulse_ticks > 0 {
            self.action_pulse_ticks -= 1;
            if self.action_pulse_ticks == 0 {
                self.active_action_label = None;
            }
        }
    }
}

/// Complete in-memory TUI application state.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub struct AppState {
    pub viewer_login: Option<String>,
    pub lists: Vec<StarList>,
    pub repos: Vec<Repository>,
    pub rate_limit: Option<RateLimit>,
    pub focus: PaneFocus,
    pub selected_sidebar: usize,
    pub selected_repo: usize,
    pub selected_repo_ids: HashSet<String>,
    pub staged_orders: HashMap<String, Vec<String>>,
    pub list_orders: HashMap<String, ListOrderState>,
    pub filter_query: String,
    pub filter_editing: bool,
    pub terminal_width: u16,
    pub terminal_height: u16,
    pub sidebar_width_pct: u16,
    pub detail_pane_height: u16,
    pub sync_status: SyncStatus,
    pub sync_progress: Option<SyncProgress>,
    pub spinner_frame: usize,
    pub animation: AnimationState,
    pub has_synced_once: bool,
    pub lists_page_size: usize,
    pub repos_page_size: usize,
    pub modal: ModalState,
    pub theme: ThemeId,
    pub toast: Option<Toast>,
    pub mutation_in_flight: bool,
    pub should_quit: bool,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            viewer_login: None,
            lists: Vec::new(),
            repos: Vec::new(),
            rate_limit: None,
            focus: PaneFocus::default(),
            selected_sidebar: 0,
            selected_repo: 0,
            selected_repo_ids: HashSet::new(),
            staged_orders: HashMap::new(),
            list_orders: HashMap::new(),
            filter_query: String::new(),
            filter_editing: false,
            terminal_width: 120,
            terminal_height: 40,
            sidebar_width_pct: DEFAULT_SIDEBAR_PCT,
            detail_pane_height: DEFAULT_DETAIL_PANE_HEIGHT,
            sync_status: SyncStatus::default(),
            sync_progress: None,
            spinner_frame: 0,
            animation: AnimationState::default(),
            has_synced_once: false,
            lists_page_size: 10,
            repos_page_size: 20,
            modal: ModalState::default(),
            theme: ThemeId::default(),
            toast: None,
            mutation_in_flight: false,
            should_quit: false,
        }
    }
}

impl AppState {
    /// Returns `true` when a background sync or push operation is currently active.
    #[must_use]
    pub fn has_active_operation(&self) -> bool {
        matches!(self.sync_status, SyncStatus::Loading)
            || matches!(self.modal, ModalState::PushInProgress(_))
    }

    /// Returns `true` when the adaptive tick loop should run at active cadence (80ms)
    /// rather than idle cadence (200ms).
    #[must_use]
    pub fn is_animation_active(&self) -> bool {
        self.has_active_operation()
            || self.mutation_in_flight
            || self.animation.action_pulse_ticks > 0
            || matches!(
                self.modal,
                ModalState::AccountAuth {
                    validating: true,
                    ..
                }
            )
    }

    /// Returns `true` during initial startup sync when no lists or repositories
    /// have been loaded yet.
    #[must_use]
    pub fn is_first_load_syncing(&self) -> bool {
        self.sync_status == SyncStatus::Loading && self.lists.is_empty() && self.repos.is_empty()
    }
    /// Creates a new `AppState` ready for initial sync.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the current Braille spinner glyph for the active `spinner_frame`.
    #[must_use]
    pub fn spinner_glyph(&self) -> &'static str {
        SPINNER_FRAMES[self.spinner_frame % SPINNER_FRAMES.len()]
    }

    /// Returns the active ordering state for the currently selected sidebar view.
    #[must_use]
    pub fn active_list_order_state(&self) -> ListOrderState {
        self.active_user_list()
            .and_then(|list| self.list_orders.get(&list.id).copied())
            .unwrap_or(ListOrderState::GitHubOrder)
    }

    /// Returns all sidebar entries in display order: `AllStars`, `Uncategorized`, then user lists.
    #[must_use]
    pub fn sidebar_entries(&self) -> Vec<SidebarEntry> {
        let mut entries = Vec::with_capacity(self.lists.len() + 2);
        entries.push(SidebarEntry::AllStars);
        entries.push(SidebarEntry::Uncategorized);
        for idx in 0..self.lists.len() {
            entries.push(SidebarEntry::List(idx));
        }
        entries
    }

    /// Returns the currently selected sidebar entry.
    #[must_use]
    pub fn active_sidebar_entry(&self) -> SidebarEntry {
        let entries = self.sidebar_entries();
        entries
            .get(self.selected_sidebar)
            .copied()
            .unwrap_or(SidebarEntry::AllStars)
    }

    /// Returns the number of repositories belonging to the given sidebar entry.
    #[must_use]
    pub fn entry_count(&self, entry: SidebarEntry) -> usize {
        match entry {
            SidebarEntry::AllStars => self.repos.len(),
            SidebarEntry::Uncategorized => self
                .repos
                .iter()
                .filter(|repo| repo.list_ids.is_empty())
                .count(),
            SidebarEntry::List(idx) => self.lists.get(idx).map_or(0, |list| list.repo_ids.len()),
        }
    }

    /// Returns the repositories visible in the right pane for the active sidebar entry,
    /// filtered by `filter_query` when non-empty.
    #[must_use]
    pub fn visible_repos(&self) -> Vec<&Repository> {
        let base: Vec<&Repository> = match self.active_sidebar_entry() {
            SidebarEntry::AllStars => self.repos.iter().collect(),
            SidebarEntry::Uncategorized => self
                .repos
                .iter()
                .filter(|repo| repo.list_ids.is_empty())
                .collect(),
            SidebarEntry::List(idx) => {
                let Some(list) = self.lists.get(idx) else {
                    return Vec::new();
                };
                let by_id: HashMap<&str, &Repository> = self
                    .repos
                    .iter()
                    .map(|repo| (repo.id.as_str(), repo))
                    .collect();
                let order = self
                    .staged_orders
                    .get(&list.id)
                    .map_or(list.repo_ids.as_slice(), Vec::as_slice);
                order
                    .iter()
                    .filter_map(|id| by_id.get(id.as_str()).copied())
                    .collect()
            }
        };
        if self.filter_query.trim().is_empty() {
            base
        } else {
            base.into_iter()
                .filter(|repo| matches_filter(repo, &self.filter_query))
                .collect()
        }
    }

    /// Returns a human-readable title for the active sidebar view (used for export defaults).
    #[must_use]
    pub fn active_view_title(&self) -> String {
        match self.active_sidebar_entry() {
            SidebarEntry::AllStars => "All Stars".to_owned(),
            SidebarEntry::Uncategorized => "Uncategorized".to_owned(),
            SidebarEntry::List(idx) => self
                .lists
                .get(idx)
                .map_or_else(|| "List".to_owned(), |l| l.name.clone()),
        }
    }

    /// Returns the currently selected repository in the right pane, if any.
    #[must_use]
    pub fn selected_repository(&self) -> Option<&Repository> {
        let visible = self.visible_repos();
        visible.get(self.selected_repo).copied()
    }

    /// Returns the names of all Star Lists containing the given repository.
    #[must_use]
    pub fn list_names_for_repo(&self, repo: &Repository) -> Vec<&str> {
        repo.list_ids
            .iter()
            .filter_map(|id| {
                self.lists
                    .iter()
                    .find(|list| list.id == *id)
                    .map(|list| list.name.as_str())
            })
            .collect()
    }

    /// Returns true if the given Star List has an unpushed staged order.
    #[must_use]
    pub fn is_list_dirty(&self, list_id: &str) -> bool {
        self.staged_orders.contains_key(list_id)
    }

    /// Returns true if the currently active Star List has an unpushed staged order.
    #[must_use]
    pub fn active_list_is_dirty(&self) -> bool {
        self.active_user_list()
            .is_some_and(|list| self.is_list_dirty(&list.id))
    }

    /// Returns true if any Star List has an unpushed staged order.
    #[must_use]
    pub fn has_dirty_orders(&self) -> bool {
        !self.staged_orders.is_empty()
    }

    /// Returns the currently active user Star List (if a user list is selected in the sidebar).
    #[must_use]
    pub fn active_user_list(&self) -> Option<&StarList> {
        match self.active_sidebar_entry() {
            SidebarEntry::List(idx) => self.lists.get(idx),
            SidebarEntry::AllStars | SidebarEntry::Uncategorized => None,
        }
    }

    /// Returns the active order (staged if dirty, else synced) for a given `StarList`.
    #[must_use]
    pub fn effective_list_order<'a>(&'a self, list: &'a StarList) -> &'a [String] {
        self.staged_orders
            .get(&list.id)
            .map_or(list.repo_ids.as_slice(), Vec::as_slice)
    }

    /// Clamps `selected_sidebar` and `selected_repo` to valid bounds.
    pub fn clamp_selections(&mut self) {
        let max_sidebar = self.sidebar_entries().len().saturating_sub(1);
        if self.selected_sidebar > max_sidebar {
            self.selected_sidebar = max_sidebar;
        }
        let max_repo = self.visible_repos().len().saturating_sub(1);
        if self.selected_repo > max_repo {
            self.selected_repo = max_repo;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toast_normalizes_trailing_periods_but_preserves_ellipsis() {
        assert_eq!(
            Toast::info("No list membership changes.").message,
            "No list membership changes"
        );
        assert_eq!(
            Toast::success("Created list \"Rust\".").message,
            "Created list \"Rust\""
        );
        assert_eq!(
            Toast::error("Export failed: disk full.").message,
            "Export failed: disk full"
        );
        assert_eq!(
            Toast::info("Mutation already in flight...").message,
            "Mutation already in flight..."
        );
    }
}

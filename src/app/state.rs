use std::collections::HashMap;

use crate::domain::{RateLimit, Repository, StarList};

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

/// Complete in-memory TUI application state.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AppState {
    pub lists: Vec<StarList>,
    pub repos: Vec<Repository>,
    pub rate_limit: Option<RateLimit>,
    pub focus: PaneFocus,
    pub selected_sidebar: usize,
    pub selected_repo: usize,
    pub sync_status: SyncStatus,
    pub should_quit: bool,
}

impl AppState {
    /// Creates a new `AppState` ready for initial sync.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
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

    /// Returns the repositories visible in the right pane for the active sidebar entry.
    #[must_use]
    pub fn visible_repos(&self) -> Vec<&Repository> {
        match self.active_sidebar_entry() {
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
                list.repo_ids
                    .iter()
                    .filter_map(|id| by_id.get(id.as_str()).copied())
                    .collect()
            }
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

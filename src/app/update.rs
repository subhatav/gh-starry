use crate::app::action::{Action, Effect};
use crate::app::state::{AppState, PaneFocus, SyncStatus};

/// Pure Elm-style state transition: `(AppState, Action) -> (mutated AppState, Vec<Effect>)`.
#[must_use]
pub fn update(state: &mut AppState, action: Action) -> Vec<Effect> {
    match action {
        Action::MoveDown => {
            match state.focus {
                PaneFocus::Lists => {
                    let max_idx = state.sidebar_entries().len().saturating_sub(1);
                    let next = (state.selected_sidebar + 1).min(max_idx);
                    if next != state.selected_sidebar {
                        state.selected_sidebar = next;
                        state.selected_repo = 0;
                    }
                }
                PaneFocus::Repos => {
                    let max_idx = state.visible_repos().len().saturating_sub(1);
                    state.selected_repo = (state.selected_repo + 1).min(max_idx);
                }
            }
            Vec::new()
        }
        Action::MoveUp => {
            match state.focus {
                PaneFocus::Lists => {
                    let prev = state.selected_sidebar.saturating_sub(1);
                    if prev != state.selected_sidebar {
                        state.selected_sidebar = prev;
                        state.selected_repo = 0;
                    }
                }
                PaneFocus::Repos => {
                    state.selected_repo = state.selected_repo.saturating_sub(1);
                }
            }
            Vec::new()
        }
        Action::FocusLists => {
            state.focus = PaneFocus::Lists;
            Vec::new()
        }
        Action::FocusRepos => {
            state.focus = PaneFocus::Repos;
            Vec::new()
        }
        Action::ToggleFocus => {
            state.focus = match state.focus {
                PaneFocus::Lists => PaneFocus::Repos,
                PaneFocus::Repos => PaneFocus::Lists,
            };
            Vec::new()
        }
        Action::Refresh => {
            if state.sync_status == SyncStatus::Loading {
                return Vec::new();
            }
            state.sync_status = SyncStatus::Loading;
            vec![Effect::FetchAll]
        }
        Action::SyncSucceeded(snapshot) => {
            state.lists = snapshot.lists;
            state.repos = snapshot.repos;
            state.rate_limit = Some(snapshot.rate_limit);
            state.sync_status = SyncStatus::Idle;
            state.clamp_selections();
            Vec::new()
        }
        Action::SyncFailed(message) => {
            state.sync_status = SyncStatus::Error(message);
            Vec::new()
        }
        Action::Quit => {
            state.should_quit = true;
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::state::SidebarEntry;
    use crate::domain::{RateLimit, Repository, StarList, SyncSnapshot};

    fn sample_snapshot() -> SyncSnapshot {
        let lists = vec![
            StarList {
                id: "L1".to_owned(),
                name: "Rust TUI".to_owned(),
                description: Some("Terminal UIs".to_owned()),
                repo_ids: vec!["R1".to_owned(), "R2".to_owned()],
            },
            StarList {
                id: "L2".to_owned(),
                name: "Async".to_owned(),
                description: None,
                repo_ids: vec!["R2".to_owned()],
            },
        ];
        let repos = vec![
            Repository {
                id: "R1".to_owned(),
                name_with_owner: "ratatui/ratatui".to_owned(),
                description: Some("Rust TUI crate".to_owned()),
                stargazer_count: 12_400,
                primary_language: Some("Rust".to_owned()),
                updated_at: "2026-12-18T00:00:00Z".to_owned(),
                starred_at: "2026-12-01T00:00:00Z".to_owned(),
                url: "https://github.com/ratatui/ratatui".to_owned(),
                list_ids: vec!["L1".to_owned()],
            },
            Repository {
                id: "R2".to_owned(),
                name_with_owner: "tokio-rs/tokio".to_owned(),
                description: Some("Async runtime".to_owned()),
                stargazer_count: 28_100,
                primary_language: Some("Rust".to_owned()),
                updated_at: "2026-12-19T00:00:00Z".to_owned(),
                starred_at: "2026-12-02T00:00:00Z".to_owned(),
                url: "https://github.com/tokio-rs/tokio".to_owned(),
                list_ids: vec!["L1".to_owned(), "L2".to_owned()],
            },
            Repository {
                id: "R3".to_owned(),
                name_with_owner: "serde-rs/serde".to_owned(),
                description: None,
                stargazer_count: 9_500,
                primary_language: None,
                updated_at: "2026-12-10T00:00:00Z".to_owned(),
                starred_at: "2026-12-03T00:00:00Z".to_owned(),
                url: "https://github.com/serde-rs/serde".to_owned(),
                list_ids: Vec::new(),
            },
        ];
        SyncSnapshot {
            lists,
            repos,
            rate_limit: RateLimit {
                remaining: 4980,
                limit: 5000,
                reset_at: "2026-12-20T18:00:00Z".to_owned(),
            },
        }
    }

    #[test]
    fn empty_state_navigation_never_panics() {
        let mut state = AppState::new();
        assert_eq!(state.sidebar_entries().len(), 2);
        assert_eq!(update(&mut state, Action::MoveUp), Vec::new());
        assert_eq!(state.selected_sidebar, 0);

        assert_eq!(update(&mut state, Action::MoveDown), Vec::new());
        assert_eq!(state.selected_sidebar, 1);
        assert_eq!(update(&mut state, Action::MoveDown), Vec::new());
        assert_eq!(state.selected_sidebar, 1);

        assert_eq!(update(&mut state, Action::FocusRepos), Vec::new());
        assert_eq!(update(&mut state, Action::MoveDown), Vec::new());
        assert_eq!(update(&mut state, Action::MoveUp), Vec::new());
        assert_eq!(state.selected_repo, 0);
        assert!(state.selected_repository().is_none());
    }

    #[test]
    fn sync_succeeded_populates_virtual_views_and_lists() {
        let mut state = AppState::new();
        let effects = update(&mut state, Action::SyncSucceeded(sample_snapshot()));
        assert_eq!(effects, Vec::new());
        assert_eq!(state.sync_status, SyncStatus::Idle);
        assert_eq!(state.entry_count(SidebarEntry::AllStars), 3);
        assert_eq!(state.entry_count(SidebarEntry::Uncategorized), 1);
        assert_eq!(state.entry_count(SidebarEntry::List(0)), 2);
        assert_eq!(state.entry_count(SidebarEntry::List(1)), 1);

        // Move to Uncategorized
        let _ = update(&mut state, Action::MoveDown);
        assert_eq!(state.active_sidebar_entry(), SidebarEntry::Uncategorized);
        let uncategorized = state.visible_repos();
        assert_eq!(uncategorized.len(), 1);
        assert_eq!(uncategorized[0].id, "R3");
    }

    #[test]
    fn switching_sidebar_resets_selected_repo() {
        let mut state = AppState::new();
        let _ = update(&mut state, Action::SyncSucceeded(sample_snapshot()));
        let _ = update(&mut state, Action::FocusRepos);
        let _ = update(&mut state, Action::MoveDown);
        assert_eq!(state.selected_repo, 1);

        let _ = update(&mut state, Action::FocusLists);
        let _ = update(&mut state, Action::MoveDown);
        assert_eq!(state.selected_sidebar, 1);
        assert_eq!(state.selected_repo, 0);
    }

    #[test]
    fn toggle_focus_switches_between_lists_and_repos() {
        let mut state = AppState::new();
        assert_eq!(state.focus, PaneFocus::Lists);
        let _ = update(&mut state, Action::ToggleFocus);
        assert_eq!(state.focus, PaneFocus::Repos);
        let _ = update(&mut state, Action::ToggleFocus);
        assert_eq!(state.focus, PaneFocus::Lists);
    }

    #[test]
    fn refresh_deduplicates_while_loading() {
        let mut state = AppState::new();
        let first = update(&mut state, Action::Refresh);
        assert_eq!(first, vec![Effect::FetchAll]);
        assert_eq!(state.sync_status, SyncStatus::Loading);

        let second = update(&mut state, Action::Refresh);
        assert_eq!(second, Vec::new());
    }

    #[test]
    fn sync_failed_preserves_existing_data_and_sets_error() {
        let mut state = AppState::new();
        let _ = update(&mut state, Action::SyncSucceeded(sample_snapshot()));
        let _ = update(&mut state, Action::SyncFailed("network timeout".to_owned()));
        assert_eq!(
            state.sync_status,
            SyncStatus::Error("network timeout".to_owned())
        );
        assert_eq!(state.repos.len(), 3);
    }

    #[test]
    fn quit_sets_should_quit() {
        let mut state = AppState::new();
        assert!(!state.should_quit);
        let _ = update(&mut state, Action::Quit);
        assert!(state.should_quit);
    }
}

use crate::app::action::{Action, Effect};
use crate::app::state::{
    AppState, ListCheckbox, ModalState, PaneFocus, PushProgress, SidebarEntry, SyncStatus, Toast,
    TriState,
};
use crate::domain::{SortMode, SyncProgress, plan_minimal_reorder, sort_repo_ids, swap_adjacent};
use crate::export::{
    ExportFormat, ExportRepo, ExportScope, ExportSection, default_export_path, export_json,
    export_markdown,
};

/// Conservative default pacing delay (ms) between sequential `updateUserListsForItem` calls,
/// empirically validated above the `100ms` deterministic floor in Feature 001's spike.
pub const DEFAULT_PUSH_PACING_MS: u64 = 250;

/// Pure Elm-style state transition: `(AppState, Action) -> (mutated AppState, Vec<Effect>)`.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn update(state: &mut AppState, action: Action) -> Vec<Effect> {
    match action {
        Action::Tick => {
            if state.sync_status == SyncStatus::Loading {
                state.spinner_frame = state.spinner_frame.wrapping_add(1);
            }
            Vec::new()
        }
        Action::SyncProgress(progress) => {
            if state.sync_status == SyncStatus::Loading {
                state.sync_progress = Some(progress);
            }
            Vec::new()
        }
        Action::ViewportResized {
            lists_page_size,
            repos_page_size,
        } => {
            state.lists_page_size = lists_page_size.max(1);
            state.repos_page_size = repos_page_size.max(1);
            Vec::new()
        }
        Action::SyncSucceeded(snapshot) => {
            if let Some(login) = snapshot.viewer_login {
                state.viewer_login = Some(login);
            }
            state.lists = snapshot.lists;
            state.repos = snapshot.repos;
            state.rate_limit = Some(snapshot.rate_limit);
            state.sync_status = SyncStatus::Idle;
            state.sync_progress = None;
            state.has_synced_once = true;
            state.clamp_selections();
            Vec::new()
        }
        Action::SyncFailed(message) => {
            state.sync_status = SyncStatus::Error(message);
            state.sync_progress = None;
            Vec::new()
        }
        Action::ListCreated(new_list) => {
            let name = new_list.name.clone();
            state.lists.push(new_list);
            state.mutation_in_flight = false;
            state.toast = Some(Toast::success(format!("Created list \"{name}\"")));
            Vec::new()
        }
        Action::ListRenamed(updated_list) => {
            let name = updated_list.name.clone();
            if let Some(existing) = state.lists.iter_mut().find(|l| l.id == updated_list.id) {
                existing.name.clone_from(&updated_list.name);
                existing.description = updated_list.description;
            }
            state.mutation_in_flight = false;
            state.toast = Some(Toast::success(format!("Renamed list to \"{name}\"")));
            Vec::new()
        }
        Action::ListDeleted(deleted_id) => {
            let deleted_name = state
                .lists
                .iter()
                .find(|l| l.id == deleted_id)
                .map_or_else(|| "list".to_owned(), |l| l.name.clone());
            state.lists.retain(|l| l.id != deleted_id);
            state.staged_orders.remove(&deleted_id);
            for repo in &mut state.repos {
                repo.list_ids.retain(|id| id != &deleted_id);
            }
            state.selected_repo_ids.clear();
            state.clamp_selections();
            state.mutation_in_flight = false;
            state.toast = Some(Toast::success(format!("Deleted list \"{deleted_name}\"")));
            Vec::new()
        }
        Action::BatchMembershipsCompleted { updated, error } => {
            let count = updated.len();
            apply_membership_updates(state, &updated);
            // Clear staged orders for lists whose membership changed so order never goes stale.
            state.staged_orders.clear();
            state.mutation_in_flight = false;
            if let Some(err_msg) = error {
                state.toast = Some(Toast::error(format!(
                    "Updated {count} repo(s) before error: {err_msg}"
                )));
            } else {
                state.selected_repo_ids.clear();
                state.toast = Some(Toast::success(format!(
                    "Updated list memberships for {count} repo(s)"
                )));
            }
            state.clamp_selections();
            Vec::new()
        }
        Action::PushProgressUpdate(progress) => {
            state.modal = ModalState::PushInProgress(progress);
            Vec::new()
        }
        Action::PushCompleted {
            list_id,
            moved,
            total,
            refreshed_repo_ids,
            rate_limit,
            error,
        } => {
            if let Some(rl) = rate_limit {
                state.rate_limit = Some(rl);
            }
            if let Some(fresh_ids) = refreshed_repo_ids {
                if let Some(list) = state.lists.iter_mut().find(|l| l.id == list_id) {
                    list.repo_ids = fresh_ids;
                }
                state.staged_orders.remove(&list_id);
            }
            state.modal = ModalState::None;
            state.mutation_in_flight = false;
            state.clamp_selections();
            if let Some(err_msg) = error {
                state.toast = Some(Toast::error(format!(
                    "Moved {moved}/{total} repos before error: {err_msg}"
                )));
            } else {
                state.toast = Some(Toast::success(format!(
                    "Pushed new order ({moved} repo(s) moved)"
                )));
            }
            Vec::new()
        }
        Action::MutationFailed(message) => {
            state.mutation_in_flight = false;
            state.toast = Some(Toast::error(message));
            Vec::new()
        }
        Action::ExportCompleted(result) => {
            match result {
                Ok(path) => state.toast = Some(Toast::success(format!("Exported to {path}"))),
                Err(err) => state.toast = Some(Toast::error(format!("Export failed: {err}"))),
            }
            Vec::new()
        }
        Action::BrowserOpenCompleted(result) => {
            match result {
                Ok(url) => state.toast = Some(Toast::info(format!("Opened {url}"))),
                Err(err) => state.toast = Some(Toast::error(format!("Browser error: {err}"))),
            }
            Vec::new()
        }
        Action::AccountAuthSucceeded { login } => {
            state.lists.clear();
            state.repos.clear();
            state.rate_limit = None;
            state.staged_orders.clear();
            state.selected_repo_ids.clear();
            state.filter_query.clear();
            state.filter_editing = false;
            state.selected_sidebar = 0;
            state.selected_repo = 0;
            state.focus = PaneFocus::Lists;
            state.mutation_in_flight = false;
            state.modal = ModalState::None;
            state.viewer_login = Some(login.clone());
            state.sync_status = SyncStatus::Loading;
            state.toast = Some(Toast::success(format!("Authenticated as @{login}")));
            vec![Effect::FetchAll]
        }
        Action::AccountAuthFailed(err_msg) => {
            if let ModalState::AccountAuth {
                validating, error, ..
            } = &mut state.modal
            {
                *validating = false;
                *error = Some(err_msg);
            }
            Vec::new()
        }
        Action::ExportToggleScope => {
            let view_title = state.active_view_title();
            if let ModalState::Export {
                scope,
                format,
                path,
                validation_error,
            } = &mut state.modal
            {
                *scope = scope.toggled();
                *path = default_export_path(*scope, &view_title, *format);
                *validation_error = None;
            }
            Vec::new()
        }
        Action::ExportToggleFormat => {
            let view_title = state.active_view_title();
            if let ModalState::Export {
                scope,
                format,
                path,
                validation_error,
            } = &mut state.modal
            {
                *format = format.toggled();
                *path = default_export_path(*scope, &view_title, *format);
                *validation_error = None;
            }
            Vec::new()
        }
        Action::FilterChar(ch) => {
            if state.filter_editing {
                state.filter_query.push(ch);
                state.selected_repo = 0;
            }
            Vec::new()
        }
        Action::FilterBackspace => {
            if state.filter_editing {
                state.filter_query.pop();
                state.selected_repo = 0;
            }
            Vec::new()
        }
        Action::FilterConfirm => {
            state.filter_editing = false;
            state.clamp_selections();
            Vec::new()
        }
        Action::ClearFilter => {
            state.filter_query.clear();
            state.filter_editing = false;
            state.clamp_selections();
            Vec::new()
        }
        Action::ModalChar(ch) => {
            handle_modal_char(state, ch);
            Vec::new()
        }
        Action::ModalBackspace => {
            handle_modal_backspace(state);
            Vec::new()
        }
        Action::ModalMoveDown => {
            match &mut state.modal {
                ModalState::ManageLists {
                    entries, selected, ..
                } => {
                    let max_idx = entries.len().saturating_sub(1);
                    *selected = (*selected + 1).min(max_idx);
                }
                ModalState::SortPicker { selected } => {
                    let max_idx = SortMode::ALL.len().saturating_sub(1);
                    *selected = (*selected + 1).min(max_idx);
                }
                ModalState::RepoDetail { scroll } | ModalState::Help { scroll } => {
                    *scroll = scroll.saturating_add(1);
                }
                _ => {}
            }
            Vec::new()
        }
        Action::ModalMoveUp => {
            match &mut state.modal {
                ModalState::ManageLists { selected, .. } | ModalState::SortPicker { selected } => {
                    *selected = selected.saturating_sub(1);
                }
                ModalState::RepoDetail { scroll } | ModalState::Help { scroll } => {
                    *scroll = scroll.saturating_sub(1);
                }
                _ => {}
            }
            Vec::new()
        }
        Action::ModalPageDown => {
            const PAGE_STEP: u16 = 5;
            match &mut state.modal {
                ModalState::ManageLists {
                    entries, selected, ..
                } => {
                    let max_idx = entries.len().saturating_sub(1);
                    *selected = selected.saturating_add(usize::from(PAGE_STEP)).min(max_idx);
                }
                ModalState::RepoDetail { scroll } | ModalState::Help { scroll } => {
                    *scroll = scroll.saturating_add(PAGE_STEP);
                }
                _ => {}
            }
            Vec::new()
        }
        Action::ModalPageUp => {
            const PAGE_STEP: u16 = 5;
            match &mut state.modal {
                ModalState::ManageLists { selected, .. } => {
                    *selected = selected.saturating_sub(usize::from(PAGE_STEP));
                }
                ModalState::RepoDetail { scroll } | ModalState::Help { scroll } => {
                    *scroll = scroll.saturating_sub(PAGE_STEP);
                }
                _ => {}
            }
            Vec::new()
        }
        Action::ModalToggle => {
            if let ModalState::ManageLists {
                entries, selected, ..
            } = &mut state.modal
                && let Some(entry) = entries.get_mut(*selected)
            {
                entry.state = entry.state.toggled();
            }
            Vec::new()
        }
        Action::ModalCancel => {
            if matches!(
                state.modal,
                ModalState::AccountAuth {
                    is_onboarding: true,
                    ..
                }
            ) {
                state.should_quit = true;
            }
            state.modal = ModalState::None;
            Vec::new()
        }
        Action::ModalConfirm => handle_modal_confirm(state),
        other => {
            if state.modal != ModalState::None {
                return Vec::new();
            }
            handle_normal_action(state, &other)
        }
    }
}

#[allow(clippy::too_many_lines)]
fn handle_normal_action(state: &mut AppState, action: &Action) -> Vec<Effect> {
    match action {
        Action::MoveDown => {
            match state.focus {
                PaneFocus::Lists => {
                    let max_idx = state.sidebar_entries().len().saturating_sub(1);
                    let next = (state.selected_sidebar + 1).min(max_idx);
                    if next != state.selected_sidebar {
                        state.selected_sidebar = next;
                        state.selected_repo = 0;
                        state.selected_repo_ids.clear();
                        state.filter_query.clear();
                        state.filter_editing = false;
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
                        state.selected_repo_ids.clear();
                        state.filter_query.clear();
                        state.filter_editing = false;
                    }
                }
                PaneFocus::Repos => {
                    state.selected_repo = state.selected_repo.saturating_sub(1);
                }
            }
            Vec::new()
        }
        Action::PageDown => {
            match state.focus {
                PaneFocus::Lists => {
                    let max_idx = state.sidebar_entries().len().saturating_sub(1);
                    let step = state.lists_page_size.max(1);
                    let next = state.selected_sidebar.saturating_add(step).min(max_idx);
                    if next != state.selected_sidebar {
                        state.selected_sidebar = next;
                        state.selected_repo = 0;
                        state.selected_repo_ids.clear();
                        state.filter_query.clear();
                        state.filter_editing = false;
                    }
                }
                PaneFocus::Repos => {
                    let max_idx = state.visible_repos().len().saturating_sub(1);
                    let step = state.repos_page_size.max(1);
                    state.selected_repo = state.selected_repo.saturating_add(step).min(max_idx);
                }
            }
            Vec::new()
        }
        Action::PageUp => {
            match state.focus {
                PaneFocus::Lists => {
                    let step = state.lists_page_size.max(1);
                    let prev = state.selected_sidebar.saturating_sub(step);
                    if prev != state.selected_sidebar {
                        state.selected_sidebar = prev;
                        state.selected_repo = 0;
                        state.selected_repo_ids.clear();
                        state.filter_query.clear();
                        state.filter_editing = false;
                    }
                }
                PaneFocus::Repos => {
                    let step = state.repos_page_size.max(1);
                    state.selected_repo = state.selected_repo.saturating_sub(step);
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
        Action::ResizeSidebarShrink => {
            state.sidebar_width_pct = state
                .sidebar_width_pct
                .saturating_sub(crate::app::state::SIDEBAR_RESIZE_STEP)
                .max(crate::app::state::MIN_SIDEBAR_PCT);
            Vec::new()
        }
        Action::ResizeSidebarGrow => {
            state.sidebar_width_pct = state
                .sidebar_width_pct
                .saturating_add(crate::app::state::SIDEBAR_RESIZE_STEP)
                .min(crate::app::state::MAX_SIDEBAR_PCT);
            Vec::new()
        }
        Action::OpenRepoDetail => {
            if state.selected_repository().is_some() {
                state.modal = ModalState::RepoDetail { scroll: 0 };
            }
            Vec::new()
        }
        Action::Refresh => {
            if state.sync_status == SyncStatus::Loading {
                return Vec::new();
            }
            state.sync_status = SyncStatus::Loading;
            state.sync_progress = Some(SyncProgress::default());
            vec![Effect::FetchAll]
        }
        Action::ToggleMultiSelect => {
            if state.focus == PaneFocus::Repos
                && let Some(repo_id) = state.selected_repository().map(|r| r.id.clone())
                && !state.selected_repo_ids.remove(&repo_id)
            {
                state.selected_repo_ids.insert(repo_id);
            }
            Vec::new()
        }
        Action::ClearMultiSelect => {
            state.selected_repo_ids.clear();
            Vec::new()
        }
        Action::OpenCreateListModal => {
            if state.mutation_in_flight {
                state.toast = Some(Toast::info("Mutation already in flight..."));
                return Vec::new();
            }
            state.modal = ModalState::CreateList {
                name: String::new(),
                validation_error: None,
            };
            Vec::new()
        }
        Action::OpenRenameListModal => {
            if state.mutation_in_flight {
                state.toast = Some(Toast::info("Mutation already in flight..."));
                return Vec::new();
            }
            match state.active_sidebar_entry() {
                SidebarEntry::AllStars | SidebarEntry::Uncategorized => {
                    state.toast = Some(Toast::info(
                        "Virtual views (All Stars / Uncategorized) cannot be renamed.",
                    ));
                }
                SidebarEntry::List(idx) => {
                    if let Some(list) = state.lists.get(idx) {
                        state.modal = ModalState::RenameList {
                            list_id: list.id.clone(),
                            original_name: list.name.clone(),
                            name: list.name.clone(),
                            validation_error: None,
                        };
                    }
                }
            }
            Vec::new()
        }
        Action::OpenDeleteListModal => {
            if state.mutation_in_flight {
                state.toast = Some(Toast::info("Mutation already in flight..."));
                return Vec::new();
            }
            match state.active_sidebar_entry() {
                SidebarEntry::AllStars | SidebarEntry::Uncategorized => {
                    state.toast = Some(Toast::info(
                        "Virtual views (All Stars / Uncategorized) cannot be deleted.",
                    ));
                }
                SidebarEntry::List(idx) => {
                    if let Some(list) = state.lists.get(idx) {
                        state.modal = ModalState::ConfirmDeleteList {
                            list_id: list.id.clone(),
                            list_name: list.name.clone(),
                            repo_count: list.repo_ids.len(),
                        };
                    }
                }
            }
            Vec::new()
        }
        Action::OpenManageListsModal => {
            open_manage_lists_modal(state);
            Vec::new()
        }
        Action::OpenSortPicker => {
            if state.active_user_list().is_none() {
                state.toast = Some(Toast::info("Select a user Star List to sort and reorder."));
                return Vec::new();
            }
            state.modal = ModalState::SortPicker { selected: 0 };
            Vec::new()
        }
        Action::ReverseOrder => {
            reverse_active_list_order(state);
            Vec::new()
        }
        Action::MoveRepoDown => {
            move_selected_repo(state, true);
            Vec::new()
        }
        Action::MoveRepoUp => {
            move_selected_repo(state, false);
            Vec::new()
        }
        Action::UndoOrder => {
            undo_active_list_order(state);
            Vec::new()
        }
        Action::OpenPushConfirm => {
            open_push_confirm_modal(state);
            Vec::new()
        }
        Action::StartFilter => {
            state.filter_editing = true;
            state.focus = PaneFocus::Repos;
            Vec::new()
        }
        Action::OpenExportModal => {
            let scope = ExportScope::CurrentView;
            let format = ExportFormat::Markdown;
            let path = default_export_path(scope, &state.active_view_title(), format);
            state.modal = ModalState::Export {
                scope,
                format,
                path,
                validation_error: None,
            };
            Vec::new()
        }
        Action::OpenSelectedInBrowser => {
            if let Some(url) = state.selected_repository().map(|r| r.url.clone()) {
                return vec![Effect::OpenInBrowser { url }];
            }
            Vec::new()
        }
        Action::ToggleHelp => {
            state.modal = ModalState::Help { scroll: 0 };
            Vec::new()
        }
        Action::OpenAccountModal => {
            if state.mutation_in_flight {
                state.toast = Some(Toast::info("Mutation already in flight..."));
                return Vec::new();
            }
            let dirty_warning = if state.has_dirty_orders() {
                Some(state.staged_orders.len())
            } else {
                None
            };
            state.modal = ModalState::AccountAuth {
                input: String::new(),
                is_onboarding: false,
                validating: false,
                dirty_warning,
                error: None,
            };
            Vec::new()
        }
        Action::Quit => {
            if state.has_dirty_orders() {
                state.modal = ModalState::ConfirmQuit {
                    dirty_count: state.staged_orders.len(),
                };
            } else {
                state.should_quit = true;
            }
            Vec::new()
        }
        _ => Vec::new(),
    }
}

fn open_manage_lists_modal(state: &mut AppState) {
    if state.mutation_in_flight {
        state.toast = Some(Toast::info("Mutation already in flight..."));
        return;
    }
    if state.lists.is_empty() {
        state.toast = Some(Toast::info(
            "No Star Lists yet. Press `n` in Lists pane to create one.",
        ));
        return;
    }

    let target_repo_ids: Vec<String> = if state.selected_repo_ids.is_empty() {
        let Some(repo) = state.selected_repository() else {
            return;
        };
        vec![repo.id.clone()]
    } else {
        state
            .visible_repos()
            .into_iter()
            .filter(|r| state.selected_repo_ids.contains(&r.id))
            .map(|r| r.id.clone())
            .collect()
    };

    if target_repo_ids.is_empty() {
        return;
    }

    let total = target_repo_ids.len();
    let entries: Vec<ListCheckbox> = state
        .lists
        .iter()
        .map(|list| {
            let member_count = target_repo_ids
                .iter()
                .filter(|repo_id| {
                    state
                        .repos
                        .iter()
                        .find(|r| r.id == **repo_id)
                        .is_some_and(|r| r.list_ids.iter().any(|id| id == &list.id))
                })
                .count();
            let tri = if member_count == 0 {
                TriState::Unchecked
            } else if member_count == total {
                TriState::Checked
            } else {
                TriState::Indeterminate
            };
            ListCheckbox {
                list_id: list.id.clone(),
                list_name: list.name.clone(),
                state: tri,
            }
        })
        .collect();

    state.modal = ModalState::ManageLists {
        target_repo_ids,
        entries,
        selected: 0,
    };
}

fn handle_modal_char(state: &mut AppState, ch: char) {
    match &mut state.modal {
        ModalState::CreateList {
            name,
            validation_error,
        }
        | ModalState::RenameList {
            name,
            validation_error,
            ..
        }
        | ModalState::Export {
            path: name,
            validation_error,
            ..
        }
        | ModalState::AccountAuth {
            input: name,
            error: validation_error,
            validating: false,
            ..
        } => {
            name.push(ch);
            *validation_error = None;
        }
        _ => {}
    }
}

fn handle_modal_backspace(state: &mut AppState) {
    match &mut state.modal {
        ModalState::CreateList {
            name,
            validation_error,
        }
        | ModalState::RenameList {
            name,
            validation_error,
            ..
        }
        | ModalState::Export {
            path: name,
            validation_error,
            ..
        }
        | ModalState::AccountAuth {
            input: name,
            error: validation_error,
            validating: false,
            ..
        } => {
            name.pop();
            *validation_error = None;
        }
        _ => {}
    }
}

#[allow(clippy::too_many_lines)]
fn handle_modal_confirm(state: &mut AppState) -> Vec<Effect> {
    match std::mem::take(&mut state.modal) {
        ModalState::None | ModalState::Help { .. } | ModalState::RepoDetail { .. } => Vec::new(),
        ModalState::CreateList { name, .. } => {
            let trimmed = name.trim().to_owned();
            if trimmed.is_empty() {
                state.modal = ModalState::CreateList {
                    name,
                    validation_error: Some("List name cannot be empty.".to_owned()),
                };
                return Vec::new();
            }
            state.mutation_in_flight = true;
            state.toast = Some(Toast::info(format!("Creating list \"{trimmed}\"...")));
            vec![Effect::CreateList { name: trimmed }]
        }
        ModalState::RenameList {
            list_id,
            original_name,
            name,
            ..
        } => {
            let trimmed = name.trim().to_owned();
            if trimmed.is_empty() {
                state.modal = ModalState::RenameList {
                    list_id,
                    original_name,
                    name,
                    validation_error: Some("List name cannot be empty.".to_owned()),
                };
                return Vec::new();
            }
            if trimmed == original_name {
                return Vec::new();
            }
            state.mutation_in_flight = true;
            state.toast = Some(Toast::info(format!("Renaming list to \"{trimmed}\"...")));
            vec![Effect::RenameList {
                list_id,
                name: trimmed,
            }]
        }
        ModalState::ConfirmDeleteList {
            list_id, list_name, ..
        } => {
            state.mutation_in_flight = true;
            state.toast = Some(Toast::info(format!("Deleting list \"{list_name}\"...")));
            vec![Effect::DeleteList { list_id }]
        }
        ModalState::ManageLists {
            target_repo_ids,
            entries,
            ..
        } => {
            let updates = compute_batch_membership_updates(state, &target_repo_ids, &entries);
            if updates.is_empty() {
                state.toast = Some(Toast::info("No list membership changes."));
                return Vec::new();
            }
            let count = updates.len();
            state.mutation_in_flight = true;
            state.toast = Some(Toast::info(format!(
                "Updating list memberships for {count} repo(s)..."
            )));
            vec![Effect::UpdateRepoMemberships { updates }]
        }
        ModalState::SortPicker { selected } => {
            if let Some(&mode) = SortMode::ALL.get(selected) {
                apply_sort_to_active_list(state, mode);
            }
            Vec::new()
        }
        ModalState::ConfirmPush {
            list_id,
            list_name,
            moves,
            ..
        } => {
            let total = moves.len();
            let push_moves: Vec<(String, String, Vec<String>)> = moves
                .into_iter()
                .map(|repo_id| {
                    let (name, other_lists) =
                        state.repos.iter().find(|r| r.id == repo_id).map_or_else(
                            || (repo_id.clone(), Vec::new()),
                            |r| {
                                let others = r
                                    .list_ids
                                    .iter()
                                    .filter(|id| **id != list_id)
                                    .cloned()
                                    .collect();
                                (r.name_with_owner.clone(), others)
                            },
                        );
                    (repo_id, name, other_lists)
                })
                .collect();
            let first_repo = push_moves
                .first()
                .map_or_else(String::new, |(_, name, _)| name.clone());
            state.mutation_in_flight = true;
            state.modal = ModalState::PushInProgress(PushProgress {
                list_id: list_id.clone(),
                list_name: list_name.clone(),
                completed: 0,
                total,
                current_repo: first_repo,
            });
            vec![Effect::PushListOrder {
                list_id,
                list_name,
                moves: push_moves,
                delay_ms: DEFAULT_PUSH_PACING_MS,
            }]
        }
        ModalState::PushInProgress(progress) => {
            state.modal = ModalState::PushInProgress(progress);
            Vec::new()
        }
        ModalState::ConfirmQuit { .. } => {
            state.should_quit = true;
            Vec::new()
        }
        ModalState::Export {
            scope,
            format,
            path,
            ..
        } => {
            let trimmed = path.trim().to_owned();
            if trimmed.is_empty() {
                state.modal = ModalState::Export {
                    scope,
                    format,
                    path,
                    validation_error: Some("Output file path cannot be empty.".to_owned()),
                };
                return Vec::new();
            }
            let sections = build_export_sections(state, scope);
            let content = match format {
                ExportFormat::Markdown => export_markdown(&sections),
                ExportFormat::Json => match export_json(&sections) {
                    Ok(json) => json,
                    Err(err) => {
                        state.toast = Some(Toast::error(format!("JSON export error: {err}")));
                        return Vec::new();
                    }
                },
            };
            vec![Effect::ExportToFile {
                path: trimmed,
                content,
            }]
        }
        ModalState::AccountAuth {
            input,
            is_onboarding,
            validating,
            dirty_warning,
            ..
        } => {
            if validating {
                state.modal = ModalState::AccountAuth {
                    input,
                    is_onboarding,
                    validating: true,
                    dirty_warning,
                    error: None,
                };
                return Vec::new();
            }
            let trimmed = input.trim().to_owned();
            if trimmed.is_empty() {
                state.modal = ModalState::AccountAuth {
                    input,
                    is_onboarding,
                    validating: false,
                    dirty_warning,
                    error: Some("Token cannot be empty.".to_owned()),
                };
                return Vec::new();
            }
            state.modal = ModalState::AccountAuth {
                input,
                is_onboarding,
                validating: true,
                dirty_warning,
                error: None,
            };
            vec![Effect::ValidateAndSwitchToken { token: trimmed }]
        }
    }
}

fn build_export_sections(state: &AppState, scope: ExportScope) -> Vec<ExportSection> {
    match scope {
        ExportScope::CurrentView => {
            let title = state.active_view_title();
            let description = state.active_user_list().and_then(|l| l.description.clone());
            let repos = state
                .visible_repos()
                .into_iter()
                .map(ExportRepo::from)
                .collect();
            vec![ExportSection {
                title,
                description,
                repos,
            }]
        }
        ExportScope::AllLists => state
            .lists
            .iter()
            .map(|list| {
                let order = state.effective_list_order(list);
                let repos = order
                    .iter()
                    .filter_map(|id| state.repos.iter().find(|r| r.id == *id))
                    .map(ExportRepo::from)
                    .collect();
                ExportSection {
                    title: list.name.clone(),
                    description: list.description.clone(),
                    repos,
                }
            })
            .collect(),
    }
}

fn set_staged_order(
    state: &mut AppState,
    list_id: &str,
    synced: &[String],
    new_order: Vec<String>,
) {
    if new_order == synced {
        state.staged_orders.remove(list_id);
    } else {
        state.staged_orders.insert(list_id.to_owned(), new_order);
    }
}

fn apply_sort_to_active_list(state: &mut AppState, mode: SortMode) {
    let Some(list) = state.active_user_list().cloned() else {
        return;
    };
    let current = state.effective_list_order(&list).to_vec();
    let sorted = sort_repo_ids(&current, &state.repos, mode);
    set_staged_order(state, &list.id, &list.repo_ids, sorted);
    state.selected_repo = 0;
    state.toast = Some(Toast::info(format!("Sorted by {}", mode.label())));
}

fn reverse_active_list_order(state: &mut AppState) {
    let Some(list) = state.active_user_list().cloned() else {
        state.toast = Some(Toast::info("Select a user Star List to reverse order."));
        return;
    };
    let mut order = state.effective_list_order(&list).to_vec();
    if order.len() < 2 {
        return;
    }
    order.reverse();
    set_staged_order(state, &list.id, &list.repo_ids, order);
    state.selected_repo = 0;
}

fn move_selected_repo(state: &mut AppState, move_down: bool) {
    if state.focus != PaneFocus::Repos {
        return;
    }
    if !state.filter_query.trim().is_empty() {
        state.toast = Some(Toast::info(
            "Clear filter (Esc) before manually reordering.",
        ));
        return;
    }
    let Some(list) = state.active_user_list().cloned() else {
        state.toast = Some(Toast::info("Only user Star Lists can be reordered."));
        return;
    };
    let mut order = state.effective_list_order(&list).to_vec();
    if let Some(new_idx) = swap_adjacent(&mut order, state.selected_repo, move_down) {
        set_staged_order(state, &list.id, &list.repo_ids, order);
        state.selected_repo = new_idx;
    }
}

fn undo_active_list_order(state: &mut AppState) {
    let Some(list) = state.active_user_list().cloned() else {
        return;
    };
    if state.staged_orders.remove(&list.id).is_some() {
        state.clamp_selections();
        state.toast = Some(Toast::info(format!(
            "Discarded unsaved order for \"{}\".",
            list.name
        )));
    }
}

fn open_push_confirm_modal(state: &mut AppState) {
    if state.mutation_in_flight {
        state.toast = Some(Toast::info("Mutation already in flight..."));
        return;
    }
    let Some(list) = state.active_user_list().cloned() else {
        state.toast = Some(Toast::info(
            "Only user Star Lists can be pushed to GitHub.com.",
        ));
        return;
    };
    let Some(target) = state.staged_orders.get(&list.id) else {
        state.toast = Some(Toast::info("List order is already synced with GitHub.com."));
        return;
    };
    let plan = plan_minimal_reorder(&list.id, &list.repo_ids, target);
    if plan.moves.is_empty() {
        state.staged_orders.remove(&list.id);
        state.toast = Some(Toast::info("List order is already synced with GitHub.com."));
        return;
    }
    state.modal = ModalState::ConfirmPush {
        list_id: plan.list_id,
        list_name: list.name,
        moves: plan.moves,
        total_api_calls: plan.total_api_calls,
    };
}

/// Computes minimal `(repo_id, final_list_ids)` updates for all target repositories,
/// strictly preserving `TriState::Indeterminate` lists per repository and skipping unchanged repos.
#[must_use]
pub fn compute_batch_membership_updates(
    state: &AppState,
    target_repo_ids: &[String],
    entries: &[ListCheckbox],
) -> Vec<(String, Vec<String>)> {
    let mut updates = Vec::new();
    for repo_id in target_repo_ids {
        let Some(repo) = state.repos.iter().find(|r| r.id == *repo_id) else {
            continue;
        };
        let mut final_ids = repo.list_ids.clone();
        for entry in entries {
            match entry.state {
                TriState::Checked => {
                    if !final_ids.iter().any(|id| id == &entry.list_id) {
                        final_ids.push(entry.list_id.clone());
                    }
                }
                TriState::Unchecked => {
                    final_ids.retain(|id| id != &entry.list_id);
                }
                TriState::Indeterminate => {}
            }
        }
        if final_ids != repo.list_ids {
            updates.push((repo_id.clone(), final_ids));
        }
    }
    updates
}

fn apply_membership_updates(state: &mut AppState, updated: &[(String, Vec<String>)]) {
    for (repo_id, new_list_ids) in updated {
        if let Some(repo) = state.repos.iter_mut().find(|r| r.id == *repo_id) {
            repo.list_ids.clone_from(new_list_ids);
        }
        for list in &mut state.lists {
            let should_contain = new_list_ids.iter().any(|id| id == &list.id);
            let currently_contains = list.repo_ids.iter().any(|id| id == repo_id);
            if should_contain && !currently_contains {
                list.repo_ids.insert(0, repo_id.clone());
            } else if !should_contain && currently_contains {
                list.repo_ids.retain(|id| id != repo_id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::state::ToastKind;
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
                topics: vec!["tui".to_owned()],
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
                topics: vec!["async".to_owned()],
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
                topics: Vec::new(),
                list_ids: Vec::new(),
            },
        ];
        SyncSnapshot {
            viewer_login: Some("octocat".to_owned()),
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

        let _ = update(&mut state, Action::MoveDown);
        assert_eq!(state.active_sidebar_entry(), SidebarEntry::Uncategorized);
        let uncategorized = state.visible_repos();
        assert_eq!(uncategorized.len(), 1);
        assert_eq!(uncategorized[0].id, "R3");
    }

    #[test]
    fn switching_sidebar_resets_selected_repo_and_clears_multi_select() {
        let mut state = AppState::new();
        let _ = update(&mut state, Action::SyncSucceeded(sample_snapshot()));
        let _ = update(&mut state, Action::FocusRepos);
        let _ = update(&mut state, Action::ToggleMultiSelect);
        assert_eq!(state.selected_repo_ids.len(), 1);
        let _ = update(&mut state, Action::MoveDown);
        assert_eq!(state.selected_repo, 1);

        let _ = update(&mut state, Action::FocusLists);
        let _ = update(&mut state, Action::MoveDown);
        assert_eq!(state.selected_sidebar, 1);
        assert_eq!(state.selected_repo, 0);
        assert!(state.selected_repo_ids.is_empty());
    }

    #[test]
    fn virtual_views_block_rename_and_delete_with_toast() {
        let mut state = AppState::new();
        let _ = update(&mut state, Action::SyncSucceeded(sample_snapshot()));
        let _ = update(&mut state, Action::OpenRenameListModal);
        assert_eq!(state.modal, ModalState::None);
        assert!(
            state
                .toast
                .as_ref()
                .is_some_and(|t| t.kind == ToastKind::Info)
        );

        let _ = update(&mut state, Action::MoveDown); // Uncategorized
        let _ = update(&mut state, Action::OpenDeleteListModal);
        assert_eq!(state.modal, ModalState::None);
    }

    #[test]
    fn create_list_validates_empty_name_and_emits_effect_on_valid_name() {
        let mut state = AppState::new();
        let _ = update(&mut state, Action::OpenCreateListModal);
        assert_eq!(update(&mut state, Action::ModalConfirm), Vec::new());
        assert!(matches!(
            state.modal,
            ModalState::CreateList {
                validation_error: Some(_),
                ..
            }
        ));

        for ch in "CLI".chars() {
            let _ = update(&mut state, Action::ModalChar(ch));
        }
        let effects = update(&mut state, Action::ModalConfirm);
        assert_eq!(
            effects,
            vec![Effect::CreateList {
                name: "CLI".to_owned()
            }]
        );
        assert!(state.mutation_in_flight);

        let _ = update(
            &mut state,
            Action::ListCreated(StarList {
                id: "L3".to_owned(),
                name: "CLI".to_owned(),
                description: None,
                repo_ids: Vec::new(),
            }),
        );
        assert!(!state.mutation_in_flight);
        assert_eq!(state.lists.len(), 1);
    }

    #[test]
    fn delete_list_removes_list_and_cleans_repo_memberships() {
        let mut state = AppState::new();
        let _ = update(&mut state, Action::SyncSucceeded(sample_snapshot()));
        let _ = update(&mut state, Action::MoveDown); // Uncategorized
        let _ = update(&mut state, Action::MoveDown); // L1 (Rust TUI)
        let _ = update(&mut state, Action::OpenDeleteListModal);
        assert!(matches!(
            state.modal,
            ModalState::ConfirmDeleteList { repo_count: 2, .. }
        ));
        let effects = update(&mut state, Action::ModalConfirm);
        assert_eq!(
            effects,
            vec![Effect::DeleteList {
                list_id: "L1".to_owned()
            }]
        );

        let _ = update(&mut state, Action::ListDeleted("L1".to_owned()));
        assert_eq!(state.lists.len(), 1);
        assert_eq!(state.repos[0].list_ids, Vec::<String>::new());
        assert_eq!(state.repos[1].list_ids, vec!["L2"]);
    }

    #[test]
    fn batch_manage_lists_preserves_indeterminate_and_skips_unchanged() {
        let mut state = AppState::new();
        let _ = update(&mut state, Action::SyncSucceeded(sample_snapshot()));
        let _ = update(&mut state, Action::FocusRepos);
        // Select R1 (in L1) and R2 (in L1, L2)
        let _ = update(&mut state, Action::ToggleMultiSelect);
        let _ = update(&mut state, Action::MoveDown);
        let _ = update(&mut state, Action::ToggleMultiSelect);
        let _ = update(&mut state, Action::OpenManageListsModal);

        // L1 is Checked (both R1 & R2), L2 is Indeterminate (only R2)
        if let ModalState::ManageLists { entries, .. } = &state.modal {
            assert_eq!(entries[0].state, TriState::Checked);
            assert_eq!(entries[1].state, TriState::Indeterminate);
        } else {
            panic!("expected ManageLists modal");
        }

        // Toggle L1 (Checked -> Unchecked); leave L2 Indeterminate
        let _ = update(&mut state, Action::ModalToggle);
        let effects = update(&mut state, Action::ModalConfirm);
        assert_eq!(
            effects,
            vec![Effect::UpdateRepoMemberships {
                updates: vec![
                    ("R1".to_owned(), Vec::new()),
                    ("R2".to_owned(), vec!["L2".to_owned()]),
                ]
            }]
        );

        // Simulate partial mid-batch failure (R1 succeeded, R2 failed)
        let _ = update(
            &mut state,
            Action::BatchMembershipsCompleted {
                updated: vec![("R1".to_owned(), Vec::new())],
                error: Some("rate limit".to_owned()),
            },
        );
        assert!(!state.mutation_in_flight);
        assert_eq!(state.repos[0].list_ids, Vec::<String>::new());
        assert_eq!(state.repos[1].list_ids, vec!["L1", "L2"]);
        assert!(
            state
                .toast
                .as_ref()
                .is_some_and(|t| t.kind == ToastKind::Error)
        );
    }

    #[test]
    fn toggle_focus_refresh_and_quit_still_work() {
        let mut state = AppState::new();
        let _ = update(&mut state, Action::ToggleFocus);
        assert_eq!(state.focus, PaneFocus::Repos);
        let first = update(&mut state, Action::Refresh);
        assert_eq!(first, vec![Effect::FetchAll]);
        assert_eq!(update(&mut state, Action::Refresh), Vec::new());
        let _ = update(&mut state, Action::Quit);
        assert!(state.should_quit);
    }

    #[test]
    fn manual_reorder_reverse_undo_and_dirty_quit_guard() {
        let mut state = AppState::new();
        let _ = update(&mut state, Action::SyncSucceeded(sample_snapshot()));
        // Navigate to L1 (Rust TUI: ["R1", "R2"])
        let _ = update(&mut state, Action::MoveDown);
        let _ = update(&mut state, Action::MoveDown);
        let _ = update(&mut state, Action::FocusRepos);

        // Move R1 down -> ["R2", "R1"]
        let _ = update(&mut state, Action::MoveRepoDown);
        assert!(state.is_list_dirty("L1"));
        assert_eq!(state.selected_repo, 1);

        // Quit while dirty opens ConfirmQuit instead of quitting immediately
        let _ = update(&mut state, Action::Quit);
        assert!(!state.should_quit);
        assert!(matches!(
            state.modal,
            ModalState::ConfirmQuit { dirty_count: 1 }
        ));
        let _ = update(&mut state, Action::ModalCancel);

        // Undo clears dirty state
        let _ = update(&mut state, Action::UndoOrder);
        assert!(!state.is_list_dirty("L1"));

        // Reverse twice auto-clears dirty state
        let _ = update(&mut state, Action::ReverseOrder);
        assert!(state.is_list_dirty("L1"));
        let _ = update(&mut state, Action::ReverseOrder);
        assert!(!state.is_list_dirty("L1"));
    }

    #[test]
    fn push_confirm_and_mid_push_failure_reconcile_cleanly() {
        let mut state = AppState::new();
        let _ = update(&mut state, Action::SyncSucceeded(sample_snapshot()));
        let _ = update(&mut state, Action::MoveDown);
        let _ = update(&mut state, Action::MoveDown); // L1: ["R1", "R2"]
        let _ = update(&mut state, Action::ReverseOrder); // staged: ["R2", "R1"]

        let _ = update(&mut state, Action::OpenPushConfirm);
        assert!(matches!(
            state.modal,
            ModalState::ConfirmPush {
                total_api_calls: 2,
                ..
            }
        ));

        let effects = update(&mut state, Action::ModalConfirm);
        assert_eq!(effects.len(), 1);
        assert!(state.mutation_in_flight);
        assert!(matches!(state.modal, ModalState::PushInProgress(_)));

        let _ = update(
            &mut state,
            Action::PushCompleted {
                list_id: "L1".to_owned(),
                moved: 0,
                total: 1,
                refreshed_repo_ids: Some(vec!["R1".to_owned(), "R2".to_owned()]),
                rate_limit: None,
                error: Some("network error".to_owned()),
            },
        );
        assert!(!state.mutation_in_flight);
        assert!(!state.is_list_dirty("L1"));
        assert_eq!(state.modal, ModalState::None);
        assert!(
            state
                .toast
                .as_ref()
                .is_some_and(|t| t.kind == ToastKind::Error)
        );
    }

    #[test]
    fn filter_blocks_manual_reorder_and_export_and_browser_emit_effects() {
        let mut state = AppState::new();
        let _ = update(&mut state, Action::SyncSucceeded(sample_snapshot()));
        let _ = update(&mut state, Action::MoveDown);
        let _ = update(&mut state, Action::MoveDown); // L1

        // Start filter and type "tui"
        let _ = update(&mut state, Action::StartFilter);
        for ch in "tui".chars() {
            let _ = update(&mut state, Action::FilterChar(ch));
        }
        let _ = update(&mut state, Action::FilterConfirm);
        assert_eq!(state.visible_repos().len(), 1);

        // Manual reorder while filtered is blocked
        let _ = update(&mut state, Action::MoveRepoDown);
        assert!(!state.is_list_dirty("L1"));

        // Open in browser emits OpenInBrowser effect
        let browser = update(&mut state, Action::OpenSelectedInBrowser);
        assert_eq!(
            browser,
            vec![Effect::OpenInBrowser {
                url: "https://github.com/ratatui/ratatui".to_owned()
            }]
        );

        // Export modal emits ExportToFile effect
        let _ = update(&mut state, Action::OpenExportModal);
        let exported = update(&mut state, Action::ModalConfirm);
        assert_eq!(exported.len(), 1);
        assert!(matches!(exported[0], Effect::ExportToFile { .. }));

        // Help overlay toggles cleanly
        let _ = update(&mut state, Action::ToggleHelp);
        assert_eq!(state.modal, ModalState::Help { scroll: 0 });
        let _ = update(&mut state, Action::ModalCancel);
        assert_eq!(state.modal, ModalState::None);
    }

    #[test]
    fn onboarding_modal_validates_empty_token_and_quits_on_esc() {
        let mut state = AppState::new();
        state.modal = ModalState::AccountAuth {
            input: String::new(),
            is_onboarding: true,
            validating: false,
            dirty_warning: None,
            error: None,
        };
        assert_eq!(update(&mut state, Action::ModalConfirm), Vec::new());
        assert!(matches!(
            state.modal,
            ModalState::AccountAuth { error: Some(_), .. }
        ));

        let _ = update(&mut state, Action::ModalCancel);
        assert!(state.should_quit);
    }

    #[test]
    fn account_switch_warns_when_dirty_and_clears_state_on_success() {
        let mut state = AppState::new();
        let _ = update(&mut state, Action::SyncSucceeded(sample_snapshot()));
        assert_eq!(state.viewer_login.as_deref(), Some("octocat"));

        // Make L1 dirty
        let _ = update(&mut state, Action::MoveDown);
        let _ = update(&mut state, Action::MoveDown);
        let _ = update(&mut state, Action::ReverseOrder);
        assert!(state.has_dirty_orders());

        // Open Account modal -> dirty_warning = Some(1)
        let _ = update(&mut state, Action::OpenAccountModal);
        assert!(matches!(
            state.modal,
            ModalState::AccountAuth {
                is_onboarding: false,
                dirty_warning: Some(1),
                ..
            }
        ));

        // Enter token and confirm
        for ch in "ghp_test123".chars() {
            let _ = update(&mut state, Action::ModalChar(ch));
        }
        let effects = update(&mut state, Action::ModalConfirm);
        assert_eq!(
            effects,
            vec![Effect::ValidateAndSwitchToken {
                token: "ghp_test123".to_owned()
            }]
        );

        // Simulate failure -> stays open with error
        let _ = update(
            &mut state,
            Action::AccountAuthFailed("401 Unauthorized".to_owned()),
        );
        assert!(matches!(
            state.modal,
            ModalState::AccountAuth {
                validating: false,
                error: Some(_),
                ..
            }
        ));

        // Simulate success -> clears all previous state and triggers FetchAll
        let sync_effects = update(
            &mut state,
            Action::AccountAuthSucceeded {
                login: "hubot".to_owned(),
            },
        );
        assert_eq!(sync_effects, vec![Effect::FetchAll]);
        assert_eq!(state.viewer_login.as_deref(), Some("hubot"));
        assert_eq!(state.lists.len(), 0);
        assert_eq!(state.repos.len(), 0);
        assert!(!state.has_dirty_orders());
        assert_eq!(state.modal, ModalState::None);
    }

    #[test]
    fn sidebar_resize_steps_and_clamps_to_bounds() {
        let mut state = AppState::new();
        assert_eq!(
            state.sidebar_width_pct,
            crate::app::state::DEFAULT_SIDEBAR_PCT
        );

        let _ = update(&mut state, Action::ResizeSidebarShrink);
        assert_eq!(state.sidebar_width_pct, 28);

        for _ in 0..20 {
            let _ = update(&mut state, Action::ResizeSidebarShrink);
        }
        assert_eq!(state.sidebar_width_pct, crate::app::state::MIN_SIDEBAR_PCT);

        for _ in 0..30 {
            let _ = update(&mut state, Action::ResizeSidebarGrow);
        }
        assert_eq!(state.sidebar_width_pct, crate::app::state::MAX_SIDEBAR_PCT);
    }

    #[test]
    fn repo_detail_modal_opens_scrolls_and_closes() {
        let mut state = AppState::new();
        // Empty repo list -> no-op
        let _ = update(&mut state, Action::OpenRepoDetail);
        assert_eq!(state.modal, ModalState::None);

        let _ = update(&mut state, Action::SyncSucceeded(sample_snapshot()));
        let _ = update(&mut state, Action::OpenRepoDetail);
        assert_eq!(state.modal, ModalState::RepoDetail { scroll: 0 });

        let _ = update(&mut state, Action::ModalMoveUp);
        assert_eq!(state.modal, ModalState::RepoDetail { scroll: 0 });

        let _ = update(&mut state, Action::ModalMoveDown);
        let _ = update(&mut state, Action::ModalMoveDown);
        assert_eq!(state.modal, ModalState::RepoDetail { scroll: 2 });

        let _ = update(&mut state, Action::ModalMoveUp);
        assert_eq!(state.modal, ModalState::RepoDetail { scroll: 1 });

        let _ = update(&mut state, Action::ModalCancel);
        assert_eq!(state.modal, ModalState::None);
    }

    #[test]
    fn tick_and_sync_progress_update_spinner_and_live_counts() {
        let mut state = AppState::new();
        // Idle -> Tick does not advance spinner
        let _ = update(&mut state, Action::Tick);
        assert_eq!(state.spinner_frame, 0);

        let _ = update(&mut state, Action::Refresh);
        assert_eq!(state.sync_status, SyncStatus::Loading);
        assert!(state.sync_progress.is_some());

        let _ = update(&mut state, Action::Tick);
        assert_eq!(state.spinner_frame, 1);

        let progress = SyncProgress {
            phase: crate::domain::SyncPhase::FetchingRepos,
            lists_loaded: 2,
            lists_total: Some(2),
            repos_loaded: 100,
            repos_total: None,
        };
        let _ = update(&mut state, Action::SyncProgress(progress.clone()));
        assert_eq!(state.sync_progress, Some(progress));

        let _ = update(&mut state, Action::SyncSucceeded(sample_snapshot()));
        assert!(state.has_synced_once);
        assert_eq!(state.sync_progress, None);
        assert_eq!(state.sync_status, SyncStatus::Idle);
    }

    #[test]
    fn page_down_and_page_up_jump_and_clamp_in_both_panes() {
        let mut state = AppState::new();
        for i in 0..10 {
            state.lists.push(StarList {
                id: format!("L{i}"),
                name: format!("List {i}"),
                description: None,
                repo_ids: Vec::new(),
            });
        }
        for i in 0..25 {
            state.repos.push(Repository {
                id: format!("R{i}"),
                name_with_owner: format!("org/repo-{i}"),
                description: None,
                stargazer_count: 10,
                primary_language: None,
                updated_at: "2026-12-20T00:00:00Z".to_owned(),
                starred_at: "2026-12-20T00:00:00Z".to_owned(),
                url: format!("https://github.com/org/repo-{i}"),
                topics: Vec::new(),
                list_ids: Vec::new(),
            });
        }

        let _ = update(
            &mut state,
            Action::ViewportResized {
                lists_page_size: 4,
                repos_page_size: 10,
            },
        );

        // Lists pane: 2 Views + 10 Lists = 12 entries (indices 0..=11)
        state.focus = PaneFocus::Lists;
        let _ = update(&mut state, Action::PageDown);
        assert_eq!(state.selected_sidebar, 4);
        let _ = update(&mut state, Action::PageDown);
        assert_eq!(state.selected_sidebar, 8);
        let _ = update(&mut state, Action::PageDown);
        assert_eq!(state.selected_sidebar, 11); // clamped
        let _ = update(&mut state, Action::PageUp);
        assert_eq!(state.selected_sidebar, 7);
        let _ = update(&mut state, Action::PageUp);
        let _ = update(&mut state, Action::PageUp);
        assert_eq!(state.selected_sidebar, 0); // clamped

        // Repos pane: 25 repos (indices 0..=24)
        state.focus = PaneFocus::Repos;
        let _ = update(&mut state, Action::PageDown);
        assert_eq!(state.selected_repo, 10);
        let _ = update(&mut state, Action::PageDown);
        assert_eq!(state.selected_repo, 20);
        let _ = update(&mut state, Action::PageDown);
        assert_eq!(state.selected_repo, 24); // clamped
        let _ = update(&mut state, Action::PageUp);
        assert_eq!(state.selected_repo, 14);
        let _ = update(&mut state, Action::PageUp);
        let _ = update(&mut state, Action::PageUp);
        assert_eq!(state.selected_repo, 0); // clamped
    }
}

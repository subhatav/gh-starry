use crate::app::action::{Action, Effect};
pub use crate::app::modal_update::{DEFAULT_PUSH_PACING_MS, compute_batch_membership_updates};
use crate::app::modal_update::{
    handle_modal_backspace, handle_modal_char, handle_modal_click_item, handle_modal_confirm,
    handle_modal_scroll, open_manage_lists_modal, set_staged_order,
};
use crate::app::state::{AppState, ModalState, PaneFocus, SidebarEntry, SyncStatus, Toast};
use crate::domain::{ListOrderState, SortMode, SyncProgress, plan_minimal_reorder, swap_adjacent};
use crate::export::{ExportFormat, ExportScope, default_export_path};

/// Pure Elm-style state transition: `(AppState, Action) -> (mutated AppState, Vec<Effect>)`.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn update(state: &mut AppState, action: Action) -> Vec<Effect> {
    match action {
        Action::ForceQuit => {
            state.should_quit = true;
            Vec::new()
        }
        Action::Tick => {
            state.animation.advance();
            if let Some(toast) = &mut state.toast
                && !toast.tick()
            {
                state.toast = None;
            }
            if state.has_active_operation()
                || state.mutation_in_flight
                || matches!(
                    state.modal,
                    ModalState::AccountAuth {
                        validating: true,
                        ..
                    }
                )
            {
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
            terminal_width,
            terminal_height,
            lists_page_size,
            repos_page_size,
        } => {
            state.terminal_width = terminal_width;
            state.terminal_height = terminal_height;
            state.lists_page_size = lists_page_size.max(1);
            state.repos_page_size = repos_page_size.max(1);
            let (min_pct, max_pct) = crate::ui::effective_sidebar_pct_bounds(state.terminal_width);
            state.sidebar_width_pct = state.sidebar_width_pct.clamp(min_pct, max_pct);
            Vec::new()
        }
        Action::SyncSucceeded(snapshot) => {
            if let Some(login) = snapshot.viewer_login {
                state.viewer_login = Some(login);
            }
            state.lists = snapshot.lists;
            state.repos = snapshot.repos;
            state.rate_limit = Some(snapshot.rate_limit);
            state.list_orders.clear();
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
        Action::ListUpdated(updated_list) => {
            let name = updated_list.name.clone();
            if let Some(existing) = state.lists.iter_mut().find(|l| l.id == updated_list.id) {
                existing.name.clone_from(&updated_list.name);
                existing.description = updated_list.description;
                existing.is_private = updated_list.is_private;
            }
            state.mutation_in_flight = false;
            state.toast = Some(Toast::success(format!("Updated list \"{name}\"")));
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
                state.list_orders.remove(&list_id);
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
            if !state.filter_query.trim().is_empty() {
                state.toast = None;
                state.animation.trigger_pulse("FILTERED", 10);
            }
            Vec::new()
        }
        Action::ClearFilter => {
            let had_filter = !state.filter_query.is_empty();
            state.filter_query.clear();
            state.filter_editing = false;
            state.clamp_selections();
            if had_filter {
                state.toast = None;
                state.animation.trigger_pulse("FILTER CLEARED", 10);
            }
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
                ModalState::RepoDetail { scroll, .. }
                | ModalState::ListDetail { scroll }
                | ModalState::Help { scroll } => {
                    *scroll = scroll.saturating_add(1);
                }
                ModalState::ThemePicker {
                    cursor_family,
                    cursor_variant,
                    ..
                } => {
                    *cursor_family = cursor_family.next();
                    state.theme = crate::domain::ThemeId::new(*cursor_family, *cursor_variant);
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
                ModalState::RepoDetail { scroll, .. }
                | ModalState::ListDetail { scroll }
                | ModalState::Help { scroll } => {
                    *scroll = scroll.saturating_sub(1);
                }
                ModalState::ThemePicker {
                    cursor_family,
                    cursor_variant,
                    ..
                } => {
                    *cursor_family = cursor_family.prev();
                    state.theme = crate::domain::ThemeId::new(*cursor_family, *cursor_variant);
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
                ModalState::RepoDetail { scroll, .. }
                | ModalState::ListDetail { scroll }
                | ModalState::Help { scroll } => {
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
                ModalState::RepoDetail { scroll, .. }
                | ModalState::ListDetail { scroll }
                | ModalState::Help { scroll } => {
                    *scroll = scroll.saturating_sub(PAGE_STEP);
                }
                _ => {}
            }
            Vec::new()
        }
        Action::ModalNextField => {
            if let ModalState::ListForm { focused_field, .. } = &mut state.modal {
                *focused_field = focused_field.next();
            }
            Vec::new()
        }
        Action::ModalPrevField => {
            if let ModalState::ListForm { focused_field, .. } = &mut state.modal {
                *focused_field = focused_field.prev();
            }
            Vec::new()
        }
        Action::ModalToggle => {
            match &mut state.modal {
                ModalState::ManageLists {
                    entries, selected, ..
                } => {
                    if let Some(entry) = entries.get_mut(*selected) {
                        entry.state = entry.state.toggled();
                    }
                }
                ModalState::ListForm {
                    is_private,
                    focused_field: crate::app::ListFormField::Privacy,
                    ..
                } => {
                    *is_private = !*is_private;
                }
                ModalState::ThemePicker {
                    cursor_family,
                    cursor_variant,
                    ..
                } => {
                    *cursor_variant = cursor_variant.toggle();
                    state.theme = crate::domain::ThemeId::new(*cursor_family, *cursor_variant);
                }
                _ => {}
            }
            Vec::new()
        }
        Action::ModalClickItem(index) => {
            handle_modal_click_item(state, index);
            Vec::new()
        }
        Action::ModalScroll { delta } => {
            handle_modal_scroll(state, delta);
            Vec::new()
        }
        Action::ModalCancel => {
            if let ModalState::ThemePicker { previous, .. } = state.modal {
                state.theme = previous;
            }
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
        Action::ModalConfirm => {
            if matches!(
                state.modal,
                ModalState::ListForm { .. }
                    | ModalState::ConfirmDeleteList { .. }
                    | ModalState::ManageLists { .. }
                    | ModalState::SortPicker { .. }
                    | ModalState::ConfirmPush { .. }
            ) && block_if_syncing(state)
            {
                return Vec::new();
            }
            handle_modal_confirm(state)
        }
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
        Action::SelectViewRow(idx) => {
            if *idx < 2 {
                state.focus = PaneFocus::Lists;
                if state.selected_sidebar != *idx {
                    state.selected_sidebar = *idx;
                    state.selected_repo = 0;
                    state.selected_repo_ids.clear();
                    state.filter_query.clear();
                    state.filter_editing = false;
                }
            }
            Vec::new()
        }
        Action::SelectListRow(visible_row) => {
            state.focus = PaneFocus::Lists;
            if state.lists.is_empty() {
                return Vec::new();
            }
            let in_views = state.selected_sidebar < 2;
            let selected_list_idx = if in_views {
                0
            } else {
                state.selected_sidebar.saturating_sub(2)
            };
            let page_info = crate::domain::compute_pagination(
                state.lists.len(),
                selected_list_idx,
                state.lists_page_size.max(1),
            );
            let page_start = page_info.range_start.saturating_sub(1);
            let target_list_idx = page_start.saturating_add(*visible_row);
            if target_list_idx < state.lists.len() {
                let next_sidebar = target_list_idx.saturating_add(2);
                if state.selected_sidebar != next_sidebar {
                    state.selected_sidebar = next_sidebar;
                    state.selected_repo = 0;
                    state.selected_repo_ids.clear();
                    state.filter_query.clear();
                    state.filter_editing = false;
                }
            } else if in_views {
                state.selected_sidebar = 2;
                state.selected_repo = 0;
                state.selected_repo_ids.clear();
                state.filter_query.clear();
                state.filter_editing = false;
            }
            Vec::new()
        }
        Action::SelectRepoRow(visible_row) => {
            state.focus = PaneFocus::Repos;
            let total = state.visible_repos().len();
            if total == 0 {
                return Vec::new();
            }
            let page_info = crate::domain::compute_pagination(
                total,
                state.selected_repo,
                state.repos_page_size.max(1),
            );
            let page_start = page_info.range_start.saturating_sub(1);
            let target_idx = page_start.saturating_add(*visible_row);
            if target_idx < total {
                state.selected_repo = target_idx;
            }
            Vec::new()
        }
        Action::ScrollLists { delta } => {
            let max_idx = state.sidebar_entries().len().saturating_sub(1);
            let step = usize::from(delta.unsigned_abs());
            let next = if *delta < 0 {
                state.selected_sidebar.saturating_sub(step)
            } else {
                state.selected_sidebar.saturating_add(step).min(max_idx)
            };
            if next != state.selected_sidebar {
                state.selected_sidebar = next;
                state.selected_repo = 0;
                state.selected_repo_ids.clear();
                state.filter_query.clear();
                state.filter_editing = false;
            }
            Vec::new()
        }
        Action::ScrollRepos { delta } => {
            let max_idx = state.visible_repos().len().saturating_sub(1);
            let step = usize::from(delta.unsigned_abs());
            state.selected_repo = if *delta < 0 {
                state.selected_repo.saturating_sub(step)
            } else {
                state.selected_repo.saturating_add(step).min(max_idx)
            };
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
            let (min_pct, max_pct) = crate::ui::effective_sidebar_pct_bounds(state.terminal_width);
            state.sidebar_width_pct = state
                .sidebar_width_pct
                .clamp(min_pct, max_pct)
                .saturating_sub(crate::app::state::SIDEBAR_RESIZE_STEP)
                .clamp(min_pct, max_pct);
            Vec::new()
        }
        Action::ResizeSidebarGrow => {
            let (min_pct, max_pct) = crate::ui::effective_sidebar_pct_bounds(state.terminal_width);
            state.sidebar_width_pct = state
                .sidebar_width_pct
                .clamp(min_pct, max_pct)
                .saturating_add(crate::app::state::SIDEBAR_RESIZE_STEP)
                .clamp(min_pct, max_pct);
            Vec::new()
        }
        Action::ResizeDetailPaneShrink => {
            let current = crate::ui::compute_detail_pane_height(
                state.terminal_height,
                state.detail_pane_height,
            );
            let next = current.saturating_sub(crate::app::state::DETAIL_PANE_RESIZE_STEP);
            state.detail_pane_height =
                crate::ui::compute_detail_pane_height(state.terminal_height, next);
            let (lists_ps, repos_ps) =
                crate::ui::compute_pane_page_sizes(state.terminal_height, state.detail_pane_height);
            state.lists_page_size = lists_ps;
            state.repos_page_size = repos_ps;
            Vec::new()
        }
        Action::ResizeDetailPaneGrow => {
            let current = crate::ui::compute_detail_pane_height(
                state.terminal_height,
                state.detail_pane_height,
            );
            let next = current.saturating_add(crate::app::state::DETAIL_PANE_RESIZE_STEP);
            state.detail_pane_height =
                crate::ui::compute_detail_pane_height(state.terminal_height, next);
            let (lists_ps, repos_ps) =
                crate::ui::compute_pane_page_sizes(state.terminal_height, state.detail_pane_height);
            state.lists_page_size = lists_ps;
            state.repos_page_size = repos_ps;
            Vec::new()
        }
        Action::ResetPaneSizes => {
            state.sidebar_width_pct = crate::app::state::DEFAULT_SIDEBAR_PCT;
            state.detail_pane_height = crate::app::state::DEFAULT_DETAIL_PANE_HEIGHT;
            let (lists_ps, repos_ps) =
                crate::ui::compute_pane_page_sizes(state.terminal_height, state.detail_pane_height);
            state.lists_page_size = lists_ps;
            state.repos_page_size = repos_ps;
            Vec::new()
        }
        Action::OpenListDetail => {
            if !state.sidebar_entries().is_empty() {
                state.modal = ModalState::ListDetail { scroll: 0 };
            }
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
            if block_if_syncing(state) {
                return Vec::new();
            }
            if state.mutation_in_flight {
                state.toast = Some(Toast::info("Mutation already in flight..."));
                return Vec::new();
            }
            state.modal = ModalState::ListForm {
                mode: crate::app::ListFormMode::Create,
                name: String::new(),
                description: String::new(),
                is_private: false,
                focused_field: crate::app::ListFormField::Name,
                validation_error: None,
            };
            Vec::new()
        }
        Action::OpenEditListModal => {
            if block_if_syncing(state) {
                return Vec::new();
            }
            if state.mutation_in_flight {
                state.toast = Some(Toast::info("Mutation already in flight..."));
                return Vec::new();
            }
            match state.active_sidebar_entry() {
                SidebarEntry::AllStars | SidebarEntry::Uncategorized => {
                    state.toast = Some(Toast::info(
                        "Virtual views (All Stars / Uncategorized) cannot be edited",
                    ));
                }
                SidebarEntry::List(idx) => {
                    if let Some(list) = state.lists.get(idx) {
                        let desc = list.description.clone().unwrap_or_default();
                        state.modal = ModalState::ListForm {
                            mode: crate::app::ListFormMode::Edit {
                                list_id: list.id.clone(),
                                original_name: list.name.clone(),
                                original_description: desc.clone(),
                                original_is_private: list.is_private,
                            },
                            name: list.name.clone(),
                            description: desc,
                            is_private: list.is_private,
                            focused_field: crate::app::ListFormField::Name,
                            validation_error: None,
                        };
                    }
                }
            }
            Vec::new()
        }
        Action::OpenDeleteListModal => {
            if block_if_syncing(state) {
                return Vec::new();
            }
            if state.mutation_in_flight {
                state.toast = Some(Toast::info("Mutation already in flight..."));
                return Vec::new();
            }
            match state.active_sidebar_entry() {
                SidebarEntry::AllStars | SidebarEntry::Uncategorized => {
                    state.toast = Some(Toast::info(
                        "Virtual views (All Stars / Uncategorized) cannot be deleted",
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
            if block_if_syncing(state) {
                return Vec::new();
            }
            open_manage_lists_modal(state);
            Vec::new()
        }
        Action::OpenSortPicker => {
            if block_if_syncing(state) {
                return Vec::new();
            }
            if state.active_user_list().is_none() {
                state.toast = Some(Toast::info("Select a user Star List to sort and reorder"));
                return Vec::new();
            }
            state.modal = ModalState::SortPicker { selected: 0 };
            Vec::new()
        }
        Action::OpenThemePicker => {
            state.modal = ModalState::ThemePicker {
                previous: state.theme,
                cursor_family: state.theme.family,
                cursor_variant: state.theme.variant,
            };
            Vec::new()
        }
        Action::ReverseOrder => {
            if block_if_syncing(state) {
                return Vec::new();
            }
            if reverse_active_list_order(state) {
                state.animation.trigger_pulse("REORDERED", 10);
            }
            Vec::new()
        }
        Action::MoveRepoDown => {
            if block_if_syncing(state) {
                return Vec::new();
            }
            if move_selected_repo(state, true) {
                state.toast = None;
                state.animation.trigger_pulse("MOVED", 10);
            }
            Vec::new()
        }
        Action::MoveRepoUp => {
            if block_if_syncing(state) {
                return Vec::new();
            }
            if move_selected_repo(state, false) {
                state.toast = None;
                state.animation.trigger_pulse("MOVED", 10);
            }
            Vec::new()
        }
        Action::ResetOrder => {
            if block_if_syncing(state) {
                return Vec::new();
            }
            if reset_active_list_order(state) {
                state.animation.trigger_pulse("RESET", 10);
            }
            Vec::new()
        }
        Action::OpenPushConfirm => {
            if block_if_syncing(state) {
                return Vec::new();
            }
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
            let active_sync = state.sync_status == SyncStatus::Loading;
            let active_push = matches!(state.modal, ModalState::PushInProgress(_));
            if state.has_dirty_orders() || active_sync || active_push {
                state.modal = ModalState::ConfirmQuit {
                    dirty_count: state.staged_orders.len(),
                    active_sync,
                    active_push,
                };
            } else {
                state.should_quit = true;
            }
            Vec::new()
        }
        _ => Vec::new(),
    }
}

const SYNC_MUTATION_GUARD_MSG: &str =
    "Sync in progress — mutations are disabled until sync finishes";

fn block_if_syncing(state: &mut AppState) -> bool {
    if state.sync_status == SyncStatus::Loading {
        state.toast = Some(Toast::info(SYNC_MUTATION_GUARD_MSG));
        return true;
    }
    false
}

fn reverse_active_list_order(state: &mut AppState) -> bool {
    let Some(list) = state.active_user_list().cloned() else {
        state.toast = Some(Toast::info("Select a user Star List to reverse order"));
        return false;
    };
    let mut order = state.effective_list_order(&list).to_vec();
    if order.len() < 2 {
        return false;
    }
    order.reverse();
    set_staged_order(state, &list.id, &list.repo_ids, order);
    let current_order = state
        .list_orders
        .get(&list.id)
        .copied()
        .unwrap_or(ListOrderState::GitHubOrder);
    let next_order = if !state.is_list_dirty(&list.id)
        && matches!(current_order, ListOrderState::Custom { .. })
    {
        ListOrderState::GitHubOrder
    } else {
        current_order.toggle_reverse()
    };
    if next_order == ListOrderState::GitHubOrder {
        state.list_orders.remove(&list.id);
    } else {
        state.list_orders.insert(list.id.clone(), next_order);
    }
    state.selected_repo = 0;
    state.toast = Some(Toast::info(next_order.status_message()));
    true
}

fn move_selected_repo(state: &mut AppState, move_down: bool) -> bool {
    if state.focus != PaneFocus::Repos {
        return false;
    }
    if !state.filter_query.trim().is_empty() {
        state.toast = Some(Toast::info("Clear filter (Esc) before manually reordering"));
        return false;
    }
    let Some(list) = state.active_user_list().cloned() else {
        state.toast = Some(Toast::info("Only user Star Lists can be reordered"));
        return false;
    };
    let mut order = state.effective_list_order(&list).to_vec();
    if let Some(new_idx) = swap_adjacent(&mut order, state.selected_repo, move_down) {
        set_staged_order(state, &list.id, &list.repo_ids, order);
        if state.is_list_dirty(&list.id) {
            state
                .list_orders
                .insert(list.id.clone(), ListOrderState::Custom { reversed: false });
        } else {
            state.list_orders.remove(&list.id);
        }
        state.selected_repo = new_idx;
        return true;
    }
    false
}

fn reset_active_list_order(state: &mut AppState) -> bool {
    let Some(list) = state.active_user_list().cloned() else {
        return false;
    };
    let cleared_order = state.staged_orders.remove(&list.id).is_some();
    let cleared_state = state.list_orders.remove(&list.id).is_some();
    if cleared_order || cleared_state {
        state.clamp_selections();
        state.toast = Some(Toast::info(format!("Reset order for \"{}\"", list.name)));
        return true;
    }
    false
}

fn open_push_confirm_modal(state: &mut AppState) {
    if state.mutation_in_flight {
        state.toast = Some(Toast::info("Mutation already in flight..."));
        return;
    }
    let Some(list) = state.active_user_list().cloned() else {
        state.toast = Some(Toast::info(
            "Only user Star Lists can be pushed to GitHub.com",
        ));
        return;
    };
    let Some(target) = state.staged_orders.get(&list.id) else {
        state.toast = Some(Toast::info("List order is already synced with GitHub.com"));
        return;
    };
    let plan = plan_minimal_reorder(&list.id, &list.repo_ids, target);
    if plan.moves.is_empty() {
        state.staged_orders.remove(&list.id);
        state.list_orders.remove(&list.id);
        state.toast = Some(Toast::info("List order is already synced with GitHub.com"));
        return;
    }
    state.modal = ModalState::ConfirmPush {
        list_id: plan.list_id,
        list_name: list.name,
        moves: plan.moves,
        total_api_calls: plan.total_api_calls,
    };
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
    use crate::app::TriState;
    use crate::app::state::ToastKind;
    use crate::domain::{RateLimit, Repository, StarList, SyncSnapshot};

    fn sample_snapshot() -> SyncSnapshot {
        let lists = vec![
            StarList {
                id: "L1".to_owned(),
                name: "Rust TUI".to_owned(),
                description: Some("Terminal UIs".to_owned()),
                is_private: false,
                repo_ids: vec!["R1".to_owned(), "R2".to_owned()],
            },
            StarList {
                id: "L2".to_owned(),
                name: "Async".to_owned(),
                description: None,
                is_private: false,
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
        let _ = update(&mut state, Action::OpenEditListModal);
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
            ModalState::ListForm {
                mode: crate::app::ListFormMode::Create,
                validation_error: Some(_),
                ..
            }
        ));

        for ch in "CLI".chars() {
            let _ = update(&mut state, Action::ModalChar(ch));
        }
        let _ = update(&mut state, Action::ModalNextField);
        for ch in "Command line tools".chars() {
            let _ = update(&mut state, Action::ModalChar(ch));
        }
        let _ = update(&mut state, Action::ModalNextField);
        let _ = update(&mut state, Action::ModalToggle);
        let effects = update(&mut state, Action::ModalConfirm);
        assert_eq!(
            effects,
            vec![Effect::CreateList {
                name: "CLI".to_owned(),
                description: Some("Command line tools".to_owned()),
                is_private: true,
            }]
        );
        assert!(state.mutation_in_flight);

        let _ = update(
            &mut state,
            Action::ListCreated(StarList {
                id: "L3".to_owned(),
                name: "CLI".to_owned(),
                description: None,
                is_private: false,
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
        assert!(matches!(
            state.modal,
            ModalState::ConfirmQuit {
                active_sync: true,
                ..
            }
        ));
        let _ = update(&mut state, Action::ForceQuit);
        assert!(state.should_quit);
    }

    #[test]
    fn manual_reorder_reverse_reset_and_dirty_quit_guard() {
        let mut state = AppState::new();
        let _ = update(&mut state, Action::SyncSucceeded(sample_snapshot()));
        // Navigate to L1 (Rust TUI: ["R1", "R2"])
        let _ = update(&mut state, Action::MoveDown);
        let _ = update(&mut state, Action::MoveDown);
        let _ = update(&mut state, Action::FocusRepos);
        assert_eq!(state.active_list_order_state(), ListOrderState::GitHubOrder);

        // Move R1 down -> ["R2", "R1"]
        let _ = update(&mut state, Action::MoveRepoDown);
        assert!(state.is_list_dirty("L1"));
        assert_eq!(state.selected_repo, 1);
        assert_eq!(
            state.active_list_order_state(),
            ListOrderState::Custom { reversed: false }
        );

        // Quit while dirty opens ConfirmQuit instead of quitting immediately
        let _ = update(&mut state, Action::Quit);
        assert!(!state.should_quit);
        assert!(matches!(
            state.modal,
            ModalState::ConfirmQuit {
                dirty_count: 1,
                active_sync: false,
                active_push: false,
            }
        ));
        let _ = update(&mut state, Action::ModalCancel);

        // Reversing a 2-item Custom order ["R2", "R1"] restores ["R1", "R2"] -> GitHubOrder
        let _ = update(&mut state, Action::ReverseOrder);
        assert!(!state.is_list_dirty("L1"));
        assert_eq!(state.active_list_order_state(), ListOrderState::GitHubOrder);
        assert_eq!(
            state.toast.as_ref().map(|t| t.message.as_str()),
            Some("Order: GitHub Order")
        );

        // Moving R1 down then back up restores GitHubOrder automatically without pressing z
        let _ = update(&mut state, Action::MoveRepoDown);
        assert!(state.is_list_dirty("L1"));
        assert_eq!(
            state.active_list_order_state(),
            ListOrderState::Custom { reversed: false }
        );
        let _ = update(&mut state, Action::MoveRepoUp);
        assert!(!state.is_list_dirty("L1"));
        assert_eq!(state.active_list_order_state(), ListOrderState::GitHubOrder);

        // Move R1 down again so ResetOrder has dirty state to clear
        let _ = update(&mut state, Action::MoveRepoDown);
        assert!(state.is_list_dirty("L1"));

        // Reset clears dirty state and restores GitHubOrder
        let _ = update(&mut state, Action::ResetOrder);
        assert!(!state.is_list_dirty("L1"));
        assert_eq!(state.active_list_order_state(), ListOrderState::GitHubOrder);
        assert_eq!(
            state.toast.as_ref().map(|t| t.message.as_str()),
            Some("Reset order for \"Rust TUI\"")
        );

        // Sort by Name (index 2) then Reverse -> Sorted by Name (Z -> A)
        let _ = update(&mut state, Action::OpenSortPicker);
        let _ = update(&mut state, Action::ModalMoveDown);
        let _ = update(&mut state, Action::ModalMoveDown);
        let _ = update(&mut state, Action::ModalConfirm);
        assert_eq!(
            state.toast.as_ref().map(|t| t.message.as_str()),
            Some("Sorted by Name (A -> Z)")
        );
        let _ = update(&mut state, Action::ReverseOrder);
        assert_eq!(
            state.toast.as_ref().map(|t| t.message.as_str()),
            Some("Sorted by Name (Z -> A)")
        );
        let _ = update(&mut state, Action::ResetOrder);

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

        let (min_pct, max_pct) = crate::ui::effective_sidebar_pct_bounds(state.terminal_width);
        let _ = update(&mut state, Action::ResizeSidebarShrink);
        assert_eq!(
            state.sidebar_width_pct,
            (crate::app::state::DEFAULT_SIDEBAR_PCT - crate::app::state::SIDEBAR_RESIZE_STEP)
                .max(min_pct)
        );

        for _ in 0..20 {
            let _ = update(&mut state, Action::ResizeSidebarShrink);
        }
        assert_eq!(state.sidebar_width_pct, min_pct);

        for _ in 0..30 {
            let _ = update(&mut state, Action::ResizeSidebarGrow);
        }
        assert_eq!(state.sidebar_width_pct, max_pct);

        // First shrink keypress immediately reduces visual width (no dead overshoot)
        let max_w = crate::ui::compute_sidebar_width(state.terminal_width, state.sidebar_width_pct);
        let _ = update(&mut state, Action::ResizeSidebarShrink);
        let next_w =
            crate::ui::compute_sidebar_width(state.terminal_width, state.sidebar_width_pct);
        assert!(next_w < max_w);
    }

    #[test]
    fn detail_pane_resize_clamps_and_reset_pane_sizes_restores_both() {
        let mut state = AppState::new();
        state.terminal_width = 120;
        state.terminal_height = 30;
        assert_eq!(
            state.detail_pane_height,
            crate::app::state::DEFAULT_DETAIL_PANE_HEIGHT
        );

        let _ = update(&mut state, Action::ResizeDetailPaneGrow);
        assert_eq!(
            state.detail_pane_height,
            crate::app::state::DEFAULT_DETAIL_PANE_HEIGHT + 1
        );

        for _ in 0..30 {
            let _ = update(&mut state, Action::ResizeDetailPaneGrow);
        }
        let max_h = crate::ui::compute_detail_pane_height(state.terminal_height, u16::MAX);
        assert_eq!(state.detail_pane_height, max_h);

        let _ = update(&mut state, Action::ResizeSidebarGrow);
        assert_ne!(
            state.sidebar_width_pct,
            crate::app::state::DEFAULT_SIDEBAR_PCT
        );

        // ResetPaneSizes (|) restores BOTH sidebar_width_pct and detail_pane_height
        let _ = update(&mut state, Action::ResetPaneSizes);
        assert_eq!(
            state.sidebar_width_pct,
            crate::app::state::DEFAULT_SIDEBAR_PCT
        );
        assert_eq!(
            state.detail_pane_height,
            crate::app::state::DEFAULT_DETAIL_PANE_HEIGHT
        );

        for _ in 0..10 {
            let _ = update(&mut state, Action::ResizeDetailPaneShrink);
        }
        assert_eq!(
            state.detail_pane_height,
            crate::app::state::MIN_DETAIL_PANE_HEIGHT
        );
    }

    #[test]
    fn list_detail_modal_opens_scrolls_and_closes() {
        let mut state = AppState::new();
        let _ = update(&mut state, Action::SyncSucceeded(sample_snapshot()));
        let _ = update(&mut state, Action::OpenListDetail);
        assert_eq!(state.modal, ModalState::ListDetail { scroll: 0 });

        let _ = update(&mut state, Action::ModalMoveDown);
        assert_eq!(state.modal, ModalState::ListDetail { scroll: 1 });

        let _ = update(&mut state, Action::ModalMoveUp);
        assert_eq!(state.modal, ModalState::ListDetail { scroll: 0 });

        let _ = update(&mut state, Action::ModalCancel);
        assert_eq!(state.modal, ModalState::None);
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
                is_private: false,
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
                terminal_width: 120,
                terminal_height: 40,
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

    #[test]
    fn open_manage_lists_modal_computes_mixed_tri_state_for_multi_selection() {
        let mut state = AppState::default();
        let _ = update(&mut state, Action::SyncSucceeded(sample_snapshot()));
        // Keep L1 (contains R1 & R2) -> Checked, add L2 (R1 only) -> Indeterminate, L3 (empty) -> Unchecked
        state.lists.truncate(1);
        state.lists[0].repo_ids = vec!["R1".to_owned(), "R2".to_owned()];
        state.repos[0].list_ids = vec!["L1".to_owned(), "L2".to_owned()];
        state.repos[1].list_ids = vec!["L1".to_owned()];
        state.lists.push(crate::domain::StarList {
            id: "L2".to_owned(),
            name: "Partial".to_owned(),
            description: None,
            is_private: false,
            repo_ids: vec!["R1".to_owned()],
        });
        state.lists.push(crate::domain::StarList {
            id: "L3".to_owned(),
            name: "Empty".to_owned(),
            description: None,
            is_private: false,
            repo_ids: Vec::new(),
        });
        state.selected_repo_ids.insert("R1".to_owned());
        state.selected_repo_ids.insert("R2".to_owned());

        let _ = update(&mut state, Action::OpenManageListsModal);
        match state.modal {
            ModalState::ManageLists { entries, .. } => {
                assert_eq!(entries.len(), 3);
                assert_eq!(entries[0].state, TriState::Checked);
                assert_eq!(entries[1].state, TriState::Indeterminate);
                assert_eq!(entries[2].state, TriState::Unchecked);
            }
            other => panic!("expected ManageLists modal, got {other:?}"),
        }
    }

    #[test]
    fn edit_list_modal_prepopulates_navigates_validates_and_updates_all_fields() {
        let mut state = AppState::new();
        let _ = update(&mut state, Action::SyncSucceeded(sample_snapshot()));
        state.selected_sidebar = 2; // L1
        state.lists[0].name = "Rust".to_owned();
        state.lists[0].description = Some("Old desc".to_owned());
        state.lists[0].is_private = false;

        // Open EditList modal and verify pre-population
        let _ = update(&mut state, Action::OpenEditListModal);
        assert!(matches!(
            &state.modal,
            ModalState::ListForm {
                mode: crate::app::ListFormMode::Edit { .. },
                name,
                description,
                is_private: false,
                focused_field: crate::app::ListFormField::Name,
                ..
            } if name == "Rust" && description == "Old desc"
        ));

        // Clear Name -> validation prevents submission
        for _ in 0..4 {
            let _ = update(&mut state, Action::ModalBackspace);
        }
        let effects = update(&mut state, Action::ModalConfirm);
        assert_eq!(effects, Vec::new());
        assert!(matches!(
            &state.modal,
            ModalState::ListForm {
                validation_error: Some(_),
                ..
            }
        ));

        // Enter new Name, Tab to Description, clear it, Tab to Privacy, Space to toggle Private
        for ch in "Rustacean".chars() {
            let _ = update(&mut state, Action::ModalChar(ch));
        }
        let _ = update(&mut state, Action::ModalNextField);
        for _ in 0..8 {
            let _ = update(&mut state, Action::ModalBackspace);
        }
        let _ = update(&mut state, Action::ModalNextField);
        let _ = update(&mut state, Action::ModalToggle);

        let effects = update(&mut state, Action::ModalConfirm);
        assert_eq!(
            effects,
            vec![Effect::UpdateList {
                list_id: "L1".to_owned(),
                name: "Rustacean".to_owned(),
                description: None,
                is_private: true,
            }]
        );

        // Apply ListUpdated and verify local state
        let _ = update(
            &mut state,
            Action::ListUpdated(StarList {
                id: "L1".to_owned(),
                name: "Rustacean".to_owned(),
                description: None,
                is_private: true,
                repo_ids: Vec::new(),
            }),
        );
        assert_eq!(state.lists[0].name, "Rustacean");
        assert_eq!(state.lists[0].description, None);
        assert!(state.lists[0].is_private);
    }

    #[test]
    fn sync_mutation_guard_blocks_all_mutations_and_recovers_after_sync() {
        let mut state = AppState::new();
        let _ = update(&mut state, Action::SyncSucceeded(sample_snapshot()));
        state.selected_sidebar = 2; // L1
        state.sync_status = SyncStatus::Loading;

        let blocked_actions = [
            Action::OpenCreateListModal,
            Action::OpenEditListModal,
            Action::OpenDeleteListModal,
            Action::OpenManageListsModal,
            Action::OpenSortPicker,
            Action::ReverseOrder,
            Action::MoveRepoDown,
            Action::MoveRepoUp,
            Action::ResetOrder,
            Action::OpenPushConfirm,
        ];

        for action in blocked_actions {
            state.toast = None;
            let effects = update(&mut state, action.clone());
            assert!(effects.is_empty(), "expected no effects for {action:?}");
            assert_eq!(
                state.modal,
                ModalState::None,
                "expected no modal for {action:?}"
            );
            assert!(
                state.staged_orders.is_empty(),
                "expected no staged order change for {action:?}"
            );
            assert_eq!(
                state.toast.as_ref().map(|t| t.message.as_str()),
                Some(SYNC_MUTATION_GUARD_MSG),
                "expected sync-guard toast for {action:?}"
            );
        }

        // Read-only actions remain responsive while syncing; Quit opens ConfirmQuit during active sync,
        // and ForceQuit exits immediately.
        let _ = update(&mut state, Action::ToggleFocus);
        let _ = update(&mut state, Action::Quit);
        assert!(matches!(
            state.modal,
            ModalState::ConfirmQuit {
                active_sync: true,
                ..
            }
        ));
        let _ = update(&mut state, Action::ForceQuit);
        assert!(state.should_quit);
        state.modal = ModalState::None;

        // Once sync finishes, mutations work again.
        state.should_quit = false;
        state.sync_status = SyncStatus::Idle;
        let _ = update(&mut state, Action::OpenCreateListModal);
        assert!(matches!(state.modal, ModalState::ListForm { .. }));
    }

    #[test]
    fn tick_advances_animations_and_spinners_while_modals_are_open() {
        let mut state = AppState {
            sync_status: SyncStatus::Loading,
            modal: ModalState::Help { scroll: 0 },
            ..AppState::default()
        };
        state.animation.trigger_pulse("SORT", 2);
        assert!(state.is_animation_active());

        let _ = update(&mut state, Action::Tick);
        assert_eq!(state.animation.tick, 1);
        assert_eq!(state.animation.action_pulse_ticks, 1);
        assert_eq!(state.spinner_frame, 1);

        let _ = update(&mut state, Action::Tick);
        assert_eq!(state.animation.tick, 2);
        assert_eq!(state.animation.action_pulse_ticks, 0);
        assert!(state.animation.active_action_label.is_none());

        state.sync_status = SyncStatus::Idle;
        assert!(!state.is_animation_active());
    }

    #[test]
    fn quit_exits_immediately_when_clean_and_idle_and_force_quit_always_exits() {
        let mut clean = AppState::default();
        let _ = update(&mut clean, Action::Quit);
        assert!(clean.should_quit);
        assert_eq!(clean.modal, ModalState::None);

        let mut dirty = AppState::default();
        dirty
            .staged_orders
            .insert("L1".to_owned(), vec!["R1".to_owned()]);
        let _ = update(&mut dirty, Action::Quit);
        assert!(!dirty.should_quit);
        assert_eq!(
            dirty.modal,
            ModalState::ConfirmQuit {
                dirty_count: 1,
                active_sync: false,
                active_push: false,
            }
        );
        let _ = update(&mut dirty, Action::ForceQuit);
        assert!(dirty.should_quit);
    }

    #[test]
    fn theme_picker_live_preview_confirm_and_esc_revert_preserve_app_state() {
        use crate::domain::{ThemeFamily, ThemeId, ThemeVariant};

        let mut state = AppState::new();
        state.selected_sidebar = 1;
        state.filter_query = "rust".to_owned();
        assert_eq!(state.theme, ThemeId::default());

        // Open Theme Picker
        let effects = update(&mut state, Action::OpenThemePicker);
        assert_eq!(effects, Vec::new());
        assert!(matches!(
            state.modal,
            ModalState::ThemePicker {
                previous: ThemeId {
                    family: ThemeFamily::GitHub,
                    variant: ThemeVariant::Dark,
                },
                cursor_family: ThemeFamily::GitHub,
                cursor_variant: ThemeVariant::Dark,
            }
        ));

        // Move down -> Gruvbox Dark (live preview)
        let _ = update(&mut state, Action::ModalMoveDown);
        assert_eq!(
            state.theme,
            ThemeId::new(ThemeFamily::Gruvbox, ThemeVariant::Dark)
        );

        // Toggle variant -> Gruvbox Light (live preview)
        let _ = update(&mut state, Action::ModalToggle);
        assert_eq!(
            state.theme,
            ThemeId::new(ThemeFamily::Gruvbox, ThemeVariant::Light)
        );

        // Esc reverts to previous (GitHub Dark) and preserves sidebar & filter state
        let _ = update(&mut state, Action::ModalCancel);
        assert_eq!(state.modal, ModalState::None);
        assert_eq!(state.theme, ThemeId::default());
        assert_eq!(state.selected_sidebar, 1);
        assert_eq!(state.filter_query, "rust");

        // Re-open, move up (wraps to Gruvbox Dark), toggle to Gruvbox Light, Enter confirms
        let _ = update(&mut state, Action::OpenThemePicker);
        let _ = update(&mut state, Action::ModalMoveUp);
        let _ = update(&mut state, Action::ModalToggle);
        let _ = update(&mut state, Action::ModalConfirm);
        assert_eq!(state.modal, ModalState::None);
        assert_eq!(
            state.theme,
            ThemeId::new(ThemeFamily::Gruvbox, ThemeVariant::Light)
        );
        assert_eq!(state.selected_sidebar, 1);
        assert_eq!(state.filter_query, "rust");
        assert!(
            state
                .toast
                .as_ref()
                .is_some_and(|t| t.message.contains("GruvBox Light"))
        );
    }

    #[test]
    fn no_op_and_out_of_context_actions_never_emit_spurious_pulses() {
        let mut state = AppState::new();
        let _ = update(&mut state, Action::SyncSucceeded(sample_snapshot()));
        state.selected_sidebar = 2; // User Star List "Rust TUI" with R1, R2

        // 1. Out-of-context MoveRepoUp / MoveRepoDown while focused in Lists pane
        state.focus = PaneFocus::Lists;
        let _ = update(&mut state, Action::MoveRepoUp);
        assert_eq!(state.animation.action_pulse_ticks, 0);
        let _ = update(&mut state, Action::MoveRepoDown);
        assert_eq!(state.animation.action_pulse_ticks, 0);

        // 2. Boundary MoveRepoUp at index 0 -> no pulse
        state.focus = PaneFocus::Repos;
        state.selected_repo = 0;
        let _ = update(&mut state, Action::MoveRepoUp);
        assert_eq!(state.animation.action_pulse_ticks, 0);

        // 3. Valid MoveRepoDown -> emits "MOVED"
        let _ = update(&mut state, Action::MoveRepoDown);
        assert!(state.animation.action_pulse_ticks > 0);
        assert_eq!(state.animation.active_action_label, Some("MOVED"));

        // 4. Boundary MoveRepoDown at last index -> no pulse
        state.animation.action_pulse_ticks = 0;
        state.animation.active_action_label = None;
        let _ = update(&mut state, Action::MoveRepoDown);
        assert_eq!(state.animation.action_pulse_ticks, 0);

        // 5. ResetOrder on dirty list -> emits "RESET"; second ResetOrder -> no pulse
        let _ = update(&mut state, Action::ResetOrder);
        assert!(state.animation.action_pulse_ticks > 0);
        assert_eq!(state.animation.active_action_label, Some("RESET"));
        state.animation.action_pulse_ticks = 0;
        let _ = update(&mut state, Action::ResetOrder);
        assert_eq!(state.animation.action_pulse_ticks, 0);

        // 6. ReverseOrder on All Stars -> no pulse
        state.selected_sidebar = 0;
        let _ = update(&mut state, Action::ReverseOrder);
        assert_eq!(state.animation.action_pulse_ticks, 0);

        // 7. Empty FilterConfirm & ClearFilter -> no pulse
        let _ = update(&mut state, Action::FilterConfirm);
        assert_eq!(state.animation.action_pulse_ticks, 0);
        let _ = update(&mut state, Action::ClearFilter);
        assert_eq!(state.animation.action_pulse_ticks, 0);

        // 8. OpenThemePicker + cancel -> no pulse; confirm unchanged -> no pulse
        let _ = update(&mut state, Action::OpenThemePicker);
        assert_eq!(state.animation.action_pulse_ticks, 0);
        let _ = update(&mut state, Action::ModalCancel);
        assert_eq!(state.animation.action_pulse_ticks, 0);
        let _ = update(&mut state, Action::OpenThemePicker);
        let _ = update(&mut state, Action::ModalConfirm);
        assert_eq!(state.animation.action_pulse_ticks, 0);

        // 9. OpenSortPicker -> no pulse on open; confirm -> emits "SORT"
        state.selected_sidebar = 2;
        let _ = update(&mut state, Action::OpenSortPicker);
        assert_eq!(state.animation.action_pulse_ticks, 0);
        let _ = update(&mut state, Action::ModalConfirm);
        assert!(state.animation.action_pulse_ticks > 0);
        assert_eq!(state.animation.active_action_label, Some("SORT"));
    }

    #[test]
    fn toast_auto_expires_on_tick_and_moved_pulse_clears_stale_toast() {
        let mut state = AppState::new();
        let _ = update(&mut state, Action::SyncSucceeded(sample_snapshot()));
        state.selected_sidebar = 2; // User Star List "Rust TUI"
        state.focus = PaneFocus::Repos;

        // Pressing `v` sets a toast that expires after DEFAULT_TOAST_TTL_TICKS ticks
        let _ = update(&mut state, Action::ReverseOrder);
        assert!(state.toast.is_some());
        for _ in 0..crate::app::state::DEFAULT_TOAST_TTL_TICKS {
            let _ = update(&mut state, Action::Tick);
        }
        assert!(state.toast.is_none());
        assert_eq!(state.animation.action_pulse_ticks, 0);

        // A subsequent `MOVED` pulse clears any lingering toast so it is never shadowed
        let _ = update(&mut state, Action::ReverseOrder);
        assert!(state.toast.is_some());
        let _ = update(&mut state, Action::MoveRepoDown);
        assert!(state.toast.is_none());
        assert!(state.animation.action_pulse_ticks > 0);
        assert_eq!(state.animation.active_action_label, Some("MOVED"));
    }
}

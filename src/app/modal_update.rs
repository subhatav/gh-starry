use crate::app::action::Effect;
use crate::app::state::{
    AppState, ListCheckbox, ListFormField, ListFormMode, ModalState, PushProgress, Toast, TriState,
};
use crate::domain::{ListOrderState, SortMode, sort_repo_ids};
use crate::export::{
    ExportFormat, ExportRepo, ExportScope, ExportSection, export_json, export_markdown,
};

/// Conservative default pacing delay (ms) between sequential `updateUserListsForItem` calls,
/// empirically validated above the `100ms` deterministic floor in Feature 001's spike.
pub const DEFAULT_PUSH_PACING_MS: u64 = 250;

pub(super) fn handle_modal_click_item(state: &mut AppState, index: usize) {
    match &mut state.modal {
        ModalState::SortPicker { selected } => {
            if index < SortMode::ALL.len() {
                *selected = index;
            }
        }
        ModalState::ManageLists {
            entries, selected, ..
        } => {
            if let Some(entry) = entries.get_mut(index) {
                *selected = index;
                entry.state = match entry.state {
                    TriState::Unchecked | TriState::Indeterminate => TriState::Checked,
                    TriState::Checked => TriState::Unchecked,
                };
            }
        }
        ModalState::ThemePicker {
            cursor_family,
            cursor_variant,
            ..
        } => {
            if let Some(&family) = crate::domain::ThemeFamily::ALL.get(index) {
                if *cursor_family == family {
                    *cursor_variant = cursor_variant.toggle();
                } else {
                    *cursor_family = family;
                }
                state.theme = crate::domain::ThemeId::new(*cursor_family, *cursor_variant);
            }
        }
        _ => {}
    }
}

pub(super) fn handle_modal_scroll(state: &mut AppState, delta: i16) {
    match &mut state.modal {
        ModalState::Help { scroll }
        | ModalState::RepoDetail { scroll }
        | ModalState::ListDetail { scroll } => {
            let step = delta.unsigned_abs();
            if delta < 0 {
                *scroll = scroll.saturating_sub(step);
            } else {
                *scroll = scroll.saturating_add(step);
            }
        }
        ModalState::SortPicker { selected } => {
            let max_idx = SortMode::ALL.len().saturating_sub(1);
            if delta < 0 {
                *selected = selected.saturating_sub(1);
            } else {
                *selected = (*selected + 1).min(max_idx);
            }
        }
        ModalState::ManageLists {
            entries, selected, ..
        } => {
            let max_idx = entries.len().saturating_sub(1);
            if delta < 0 {
                *selected = selected.saturating_sub(1);
            } else {
                *selected = (*selected + 1).min(max_idx);
            }
        }
        ModalState::ThemePicker {
            cursor_family,
            cursor_variant,
            ..
        } => {
            let all = crate::domain::ThemeFamily::ALL;
            let idx = all.iter().position(|f| f == cursor_family).unwrap_or(0);
            let next_idx = if delta < 0 {
                idx.saturating_sub(1)
            } else {
                (idx + 1).min(all.len().saturating_sub(1))
            };
            if let Some(&family) = all.get(next_idx) {
                *cursor_family = family;
                state.theme = crate::domain::ThemeId::new(*cursor_family, *cursor_variant);
            }
        }
        _ => {}
    }
}

pub(super) fn open_manage_lists_modal(state: &mut AppState) {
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

pub(super) fn handle_modal_char(state: &mut AppState, ch: char) {
    match &mut state.modal {
        ModalState::Export {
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
        ModalState::ListForm {
            name,
            description,
            focused_field,
            validation_error,
            ..
        } => match focused_field {
            ListFormField::Name => {
                name.push(ch);
                *validation_error = None;
            }
            ListFormField::Description => {
                description.push(ch);
                *validation_error = None;
            }
            ListFormField::Privacy => {}
        },
        _ => {}
    }
}

pub(super) fn handle_modal_backspace(state: &mut AppState) {
    match &mut state.modal {
        ModalState::Export {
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
        ModalState::ListForm {
            name,
            description,
            focused_field,
            validation_error,
            ..
        } => match focused_field {
            ListFormField::Name => {
                name.pop();
                *validation_error = None;
            }
            ListFormField::Description => {
                description.pop();
                *validation_error = None;
            }
            ListFormField::Privacy => {}
        },
        _ => {}
    }
}

#[allow(clippy::too_many_lines)]
pub(super) fn handle_modal_confirm(state: &mut AppState) -> Vec<Effect> {
    match std::mem::take(&mut state.modal) {
        ModalState::None
        | ModalState::Help { .. }
        | ModalState::ListDetail { .. }
        | ModalState::RepoDetail { .. } => Vec::new(),
        ModalState::ListForm {
            mode,
            name,
            description,
            is_private,
            focused_field,
            ..
        } => {
            let trimmed_name = name.trim().to_owned();
            if trimmed_name.is_empty() {
                state.modal = ModalState::ListForm {
                    mode,
                    name,
                    description,
                    is_private,
                    focused_field,
                    validation_error: Some("List name cannot be empty.".to_owned()),
                };
                return Vec::new();
            }
            let trimmed_desc = description.trim().to_owned();
            let description_opt = if trimmed_desc.is_empty() {
                None
            } else {
                Some(trimmed_desc.clone())
            };
            match mode {
                ListFormMode::Create => {
                    state.mutation_in_flight = true;
                    state.toast = Some(Toast::info(format!("Creating list \"{trimmed_name}\"...")));
                    vec![Effect::CreateList {
                        name: trimmed_name,
                        description: description_opt,
                        is_private,
                    }]
                }
                ListFormMode::Edit {
                    list_id,
                    original_name,
                    original_description,
                    original_is_private,
                } => {
                    if trimmed_name == original_name
                        && trimmed_desc == original_description
                        && is_private == original_is_private
                    {
                        return Vec::new();
                    }
                    state.mutation_in_flight = true;
                    state.toast = Some(Toast::info(format!("Updating list \"{trimmed_name}\"...")));
                    vec![Effect::UpdateList {
                        list_id,
                        name: trimmed_name,
                        description: description_opt,
                        is_private,
                    }]
                }
            }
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
                state.toast = Some(Toast::info("No list membership changes"));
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
                state.animation.trigger_pulse("SORT", 10);
            }
            Vec::new()
        }
        ModalState::ThemePicker {
            previous,
            cursor_family,
            cursor_variant,
        } => {
            let next_theme = crate::domain::ThemeId::new(cursor_family, cursor_variant);
            state.theme = next_theme;
            if next_theme != previous {
                state.animation.trigger_pulse("THEME", 10);
            }
            state.toast = Some(Toast::success(format!(
                "Theme: {}",
                state.theme.display_name()
            )));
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

pub(super) fn set_staged_order(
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

fn apply_sort_to_active_list(state: &mut AppState, mode: SortMode) {
    let Some(list) = state.active_user_list().cloned() else {
        return;
    };
    let current = state.effective_list_order(&list).to_vec();
    let sorted = sort_repo_ids(&current, &state.repos, mode);
    set_staged_order(state, &list.id, &list.repo_ids, sorted);
    let order_state = ListOrderState::Sorted {
        mode,
        reversed: false,
    };
    state.list_orders.insert(list.id.clone(), order_state);
    state.selected_repo = 0;
    state.toast = Some(Toast::info(order_state.status_message()));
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

use crate::app::action::Effect;
use crate::app::state::{AppState, ListCheckbox, ModalState, PushProgress, Toast, TriState};
use crate::app::update::{
    DEFAULT_PUSH_PACING_MS, apply_sort_to_active_list, build_export_sections,
    compute_batch_membership_updates,
};
use crate::domain::SortMode;
use crate::export::{ExportFormat, export_json, export_markdown};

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

pub(super) fn handle_modal_backspace(state: &mut AppState) {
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
pub(super) fn handle_modal_confirm(state: &mut AppState) -> Vec<Effect> {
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

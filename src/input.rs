use crossterm::event::{
    KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;

use gh_starry::app::{Action, AppState, ModalState, PaneFocus};
use gh_starry::ui::hit_map::{LayoutHitMap, MouseTarget};

/// Maps a terminal mouse event to a pure `Action` using `LayoutHitMap`.
///
/// Strict-minimal scope: only left-click (`Down(Left)`) and wheel scroll (`ScrollUp`/`ScrollDown`)
/// are handled. `Moved`, `Drag`, `Up`, right/middle clicks, and double-click timing are ignored.
pub(crate) fn map_mouse_to_action(
    mouse: MouseEvent,
    area: Rect,
    state: &AppState,
) -> Option<Action> {
    let hit_map = LayoutHitMap::compute(area, state);
    if hit_map.too_small {
        return None;
    }

    let target = hit_map.hit_test(mouse.column, mouse.row);

    match mouse.kind {
        MouseEventKind::Down(MouseButton::Left) => map_left_click(target, state),
        MouseEventKind::ScrollUp => map_scroll(target, -1, state),
        MouseEventKind::ScrollDown => map_scroll(target, 1, state),
        _ => None,
    }
}

fn map_left_click(target: MouseTarget, state: &AppState) -> Option<Action> {
    match target {
        MouseTarget::ModalBackdrop => {
            if is_backdrop_dismissible(&state.modal) {
                Some(Action::ModalCancel)
            } else {
                None
            }
        }
        MouseTarget::ModalItem(idx) => Some(Action::ModalClickItem(idx)),
        MouseTarget::ModalBody | MouseTarget::DetailPane | MouseTarget::None => None,
        MouseTarget::ViewsRow(idx) => Some(Action::SelectViewRow(idx)),
        MouseTarget::ListsRow(row) => Some(Action::SelectListRow(row)),
        MouseTarget::ListsPane => Some(Action::SelectListRow(usize::MAX)),
        MouseTarget::ReposRow(row) => Some(Action::SelectRepoRow(row)),
        MouseTarget::ReposPane => Some(Action::FocusRepos),
    }
}

fn map_scroll(target: MouseTarget, delta: i16, state: &AppState) -> Option<Action> {
    if !matches!(state.modal, ModalState::None) {
        return match target {
            MouseTarget::ModalItem(_) | MouseTarget::ModalBody => {
                Some(Action::ModalScroll { delta })
            }
            _ => None,
        };
    }

    match target {
        MouseTarget::ViewsRow(_) | MouseTarget::ListsRow(_) | MouseTarget::ListsPane => {
            Some(Action::ScrollLists { delta })
        }
        MouseTarget::ReposRow(_) | MouseTarget::ReposPane => Some(Action::ScrollRepos { delta }),
        _ => None,
    }
}

const fn is_backdrop_dismissible(modal: &ModalState) -> bool {
    match modal {
        ModalState::Help { .. }
        | ModalState::RepoDetail { .. }
        | ModalState::ListDetail { .. }
        | ModalState::SortPicker { .. }
        | ModalState::ThemePicker { .. }
        | ModalState::ManageLists { .. }
        | ModalState::ListForm { .. }
        | ModalState::Export { .. } => true,
        ModalState::AccountAuth {
            is_onboarding,
            validating,
            ..
        } => !*is_onboarding && !*validating,
        ModalState::None
        | ModalState::ConfirmDeleteList { .. }
        | ModalState::ConfirmPush { .. }
        | ModalState::PushInProgress(_)
        | ModalState::ConfirmQuit { .. } => false,
    }
}

pub(crate) fn map_key_to_action(key: KeyEvent, state: &AppState) -> Option<Action> {
    if key.kind != KeyEventKind::Press {
        return None;
    }
    if key.modifiers.contains(KeyModifiers::CONTROL) && matches!(key.code, KeyCode::Char('c' | 'C'))
    {
        return Some(Action::ForceQuit);
    }

    let normalized_code = match key.code {
        KeyCode::Char(ch) => KeyCode::Char(ch.to_ascii_lowercase()),
        other => other,
    };

    if matches!(state.modal, ModalState::None) {
        map_normal_key(key, normalized_code, state)
    } else {
        map_modal_key(key, normalized_code, &state.modal)
    }
}

#[allow(clippy::too_many_lines)]
fn map_modal_key(key: KeyEvent, normalized_code: KeyCode, modal: &ModalState) -> Option<Action> {
    match modal {
        ModalState::AccountAuth { .. } => match key.code {
            KeyCode::Enter => Some(Action::ModalConfirm),
            KeyCode::Esc => Some(Action::ModalCancel),
            KeyCode::Backspace => Some(Action::ModalBackspace),
            KeyCode::Char(ch) => Some(Action::ModalChar(ch)),
            _ => None,
        },
        ModalState::ListForm { focused_field, .. } => match key.code {
            KeyCode::Tab | KeyCode::Down => Some(Action::ModalNextField),
            KeyCode::BackTab | KeyCode::Up => Some(Action::ModalPrevField),
            KeyCode::Char(' ') if *focused_field == gh_starry::app::ListFormField::Privacy => {
                Some(Action::ModalToggle)
            }
            KeyCode::Enter => Some(Action::ModalConfirm),
            KeyCode::Esc => Some(Action::ModalCancel),
            KeyCode::Backspace => Some(Action::ModalBackspace),
            KeyCode::Char(ch) => Some(Action::ModalChar(ch)),
            _ => None,
        },
        ModalState::ConfirmDeleteList { .. } | ModalState::ConfirmPush { .. } => {
            match normalized_code {
                KeyCode::Enter | KeyCode::Char('y') => Some(Action::ModalConfirm),
                KeyCode::Esc | KeyCode::Char('n' | 'q') => Some(Action::ModalCancel),
                _ => None,
            }
        }
        ModalState::ConfirmQuit { .. } => match normalized_code {
            KeyCode::Enter | KeyCode::Char('y') => Some(Action::ModalConfirm),
            KeyCode::Char('q') => Some(Action::ForceQuit),
            KeyCode::Esc | KeyCode::Char('n') => Some(Action::ModalCancel),
            _ => None,
        },
        ModalState::SortPicker { .. } => match normalized_code {
            KeyCode::Char('j') | KeyCode::Down => Some(Action::ModalMoveDown),
            KeyCode::Char('k') | KeyCode::Up => Some(Action::ModalMoveUp),
            KeyCode::Enter => Some(Action::ModalConfirm),
            KeyCode::Esc | KeyCode::Char('q') => Some(Action::ModalCancel),
            _ => None,
        },
        ModalState::PushInProgress(_) | ModalState::None => None,
        ModalState::ListDetail { .. } => {
            if key.modifiers.contains(KeyModifiers::CONTROL) {
                return match normalized_code {
                    KeyCode::Char('d') => Some(Action::ModalPageDown),
                    KeyCode::Char('u') => Some(Action::ModalPageUp),
                    _ => None,
                };
            }
            match normalized_code {
                KeyCode::Char('j') | KeyCode::Down => Some(Action::ModalMoveDown),
                KeyCode::Char('k') | KeyCode::Up => Some(Action::ModalMoveUp),
                KeyCode::PageDown => Some(Action::ModalPageDown),
                KeyCode::PageUp => Some(Action::ModalPageUp),
                KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q' | 'i') => {
                    Some(Action::ModalCancel)
                }
                _ => None,
            }
        }
        ModalState::RepoDetail { .. } => {
            if key.modifiers.contains(KeyModifiers::CONTROL) {
                return match normalized_code {
                    KeyCode::Char('d') => Some(Action::ModalPageDown),
                    KeyCode::Char('u') => Some(Action::ModalPageUp),
                    _ => None,
                };
            }
            match normalized_code {
                KeyCode::Char('j') | KeyCode::Down => Some(Action::ModalMoveDown),
                KeyCode::Char('k') | KeyCode::Up => Some(Action::ModalMoveUp),
                KeyCode::PageDown => Some(Action::ModalPageDown),
                KeyCode::PageUp => Some(Action::ModalPageUp),
                KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q' | 'i') => {
                    Some(Action::ModalCancel)
                }
                _ => None,
            }
        }
        ModalState::Help { .. } => {
            if key.modifiers.contains(KeyModifiers::CONTROL) {
                return match normalized_code {
                    KeyCode::Char('d') => Some(Action::ModalPageDown),
                    KeyCode::Char('u') => Some(Action::ModalPageUp),
                    _ => None,
                };
            }
            match normalized_code {
                KeyCode::Char('j') | KeyCode::Down => Some(Action::ModalMoveDown),
                KeyCode::Char('k') | KeyCode::Up => Some(Action::ModalMoveUp),
                KeyCode::PageDown => Some(Action::ModalPageDown),
                KeyCode::PageUp => Some(Action::ModalPageUp),
                KeyCode::Esc | KeyCode::Char('?' | 'q') => Some(Action::ModalCancel),
                _ => None,
            }
        }
        ModalState::ThemePicker { .. } => match normalized_code {
            KeyCode::Char('j') | KeyCode::Down => Some(Action::ModalMoveDown),
            KeyCode::Char('k') | KeyCode::Up => Some(Action::ModalMoveUp),
            KeyCode::Char('h' | 'l') | KeyCode::Left | KeyCode::Right => Some(Action::ModalToggle),
            KeyCode::Enter => Some(Action::ModalConfirm),
            KeyCode::Esc | KeyCode::Char('q') => Some(Action::ModalCancel),
            _ => None,
        },
        ModalState::Export { .. } => match key.code {
            KeyCode::Tab | KeyCode::Left | KeyCode::Right => Some(Action::ExportToggleScope),
            KeyCode::Up | KeyCode::Down => Some(Action::ExportToggleFormat),
            KeyCode::Enter => Some(Action::ModalConfirm),
            KeyCode::Esc => Some(Action::ModalCancel),
            KeyCode::Backspace => Some(Action::ModalBackspace),
            KeyCode::Char(ch) => Some(Action::ModalChar(ch)),
            _ => None,
        },
        ModalState::ManageLists { .. } => {
            if key.modifiers.contains(KeyModifiers::CONTROL) {
                return match normalized_code {
                    KeyCode::Char('d') => Some(Action::ModalPageDown),
                    KeyCode::Char('u') => Some(Action::ModalPageUp),
                    _ => None,
                };
            }
            match normalized_code {
                KeyCode::Char('j') | KeyCode::Down => Some(Action::ModalMoveDown),
                KeyCode::Char('k') | KeyCode::Up => Some(Action::ModalMoveUp),
                KeyCode::PageDown => Some(Action::ModalPageDown),
                KeyCode::PageUp => Some(Action::ModalPageUp),
                KeyCode::Char(' ') => Some(Action::ModalToggle),
                KeyCode::Enter => Some(Action::ModalConfirm),
                KeyCode::Esc | KeyCode::Char('q') => Some(Action::ModalCancel),
                _ => None,
            }
        }
    }
}

fn map_normal_key(key: KeyEvent, normalized_code: KeyCode, state: &AppState) -> Option<Action> {
    if state.filter_editing {
        return match key.code {
            KeyCode::Enter => Some(Action::FilterConfirm),
            KeyCode::Esc => Some(Action::ClearFilter),
            KeyCode::Backspace => Some(Action::FilterBackspace),
            KeyCode::Char(ch) => Some(Action::FilterChar(ch)),
            _ => None,
        };
    }

    if key.modifiers.contains(KeyModifiers::ALT) {
        return match key.code {
            KeyCode::Up => Some(Action::MoveRepoUp),
            KeyCode::Down => Some(Action::MoveRepoDown),
            _ => None,
        };
    }
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return match normalized_code {
            KeyCode::Char('d') => Some(Action::PageDown),
            KeyCode::Char('u') => Some(Action::PageUp),
            _ => None,
        };
    }
    match normalized_code {
        KeyCode::Char('j') | KeyCode::Down => Some(Action::MoveDown),
        KeyCode::Char('k') | KeyCode::Up => Some(Action::MoveUp),
        KeyCode::PageDown => Some(Action::PageDown),
        KeyCode::PageUp => Some(Action::PageUp),
        KeyCode::Char('h') | KeyCode::Left => Some(Action::FocusLists),
        KeyCode::Char('l') | KeyCode::Right => Some(Action::FocusRepos),
        KeyCode::Tab => Some(Action::ToggleFocus),
        KeyCode::Char('[') => Some(Action::ResizeSidebarShrink),
        KeyCode::Char(']') => Some(Action::ResizeSidebarGrow),
        KeyCode::Char('{') => Some(Action::ResizeDetailPaneShrink),
        KeyCode::Char('}') => Some(Action::ResizeDetailPaneGrow),
        KeyCode::Char('|') => Some(Action::ResetPaneSizes),
        KeyCode::Char('i') | KeyCode::Enter if state.focus == PaneFocus::Lists => {
            Some(Action::OpenListDetail)
        }
        KeyCode::Char('i') | KeyCode::Enter if state.focus == PaneFocus::Repos => {
            Some(Action::OpenRepoDetail)
        }
        KeyCode::Char(' ') => Some(Action::ToggleMultiSelect),
        KeyCode::Esc => {
            if state.filter_query.is_empty() {
                Some(Action::ClearMultiSelect)
            } else {
                Some(Action::ClearFilter)
            }
        }
        KeyCode::Char('/') => Some(Action::StartFilter),
        KeyCode::Char('e') => Some(Action::OpenExportModal),
        KeyCode::Char('o') => Some(Action::OpenSelectedInBrowser),
        KeyCode::Char('a') => Some(Action::OpenAccountModal),
        KeyCode::Char('t') => Some(Action::OpenThemePicker),
        KeyCode::Char('?') => Some(Action::ToggleHelp),
        KeyCode::Char('n') if state.focus == PaneFocus::Lists => Some(Action::OpenCreateListModal),
        KeyCode::Char('c') if state.focus == PaneFocus::Lists => Some(Action::OpenEditListModal),
        KeyCode::Char('d') if state.focus == PaneFocus::Lists => Some(Action::OpenDeleteListModal),
        KeyCode::Char('m') => Some(Action::OpenManageListsModal),
        KeyCode::Char('s') => Some(Action::OpenSortPicker),
        KeyCode::Char('v') => Some(Action::ReverseOrder),
        KeyCode::Char('z') => Some(Action::ResetOrder),
        KeyCode::Char('p') => Some(Action::OpenPushConfirm),
        KeyCode::Char('r') => Some(Action::Refresh),
        KeyCode::Char('q') => Some(Action::Quit),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    use super::*;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn alt_key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::ALT)
    }

    #[test]
    fn alt_up_and_alt_down_reorder_repos() {
        let mut state = AppState::new();
        state.focus = PaneFocus::Repos;
        assert_eq!(
            map_key_to_action(alt_key(KeyCode::Up), &state),
            Some(Action::MoveRepoUp)
        );
        assert_eq!(
            map_key_to_action(alt_key(KeyCode::Down), &state),
            Some(Action::MoveRepoDown)
        );
    }

    #[test]
    fn normal_mode_shortcuts_are_case_insensitive_with_resolved_collisions() {
        let mut state = AppState::new();
        state.focus = PaneFocus::Lists;

        let pairs: &[(char, char, Action)] = &[
            ('j', 'J', Action::MoveDown),
            ('k', 'K', Action::MoveUp),
            ('h', 'H', Action::FocusLists),
            ('l', 'L', Action::FocusRepos),
            ('n', 'N', Action::OpenCreateListModal),
            ('c', 'C', Action::OpenEditListModal),
            ('d', 'D', Action::OpenDeleteListModal),
            ('r', 'R', Action::Refresh),
            ('s', 'S', Action::OpenSortPicker),
            ('v', 'V', Action::ReverseOrder),
            ('p', 'P', Action::OpenPushConfirm),
            ('z', 'Z', Action::ResetOrder),
            ('a', 'A', Action::OpenAccountModal),
            ('m', 'M', Action::OpenManageListsModal),
            ('e', 'E', Action::OpenExportModal),
            ('o', 'O', Action::OpenSelectedInBrowser),
            ('i', 'I', Action::OpenListDetail),
            ('q', 'Q', Action::Quit),
        ];

        for (lower, upper, expected) in pairs {
            assert_eq!(
                map_key_to_action(key(KeyCode::Char(*lower)), &state),
                Some(expected.clone()),
                "lowercase '{lower}'"
            );
            assert_eq!(
                map_key_to_action(key(KeyCode::Char(*upper)), &state),
                Some(expected.clone()),
                "uppercase '{upper}'"
            );
        }
    }

    #[test]
    fn text_input_and_filter_preserve_exact_case() {
        let mut state = AppState::new();
        state.filter_editing = true;
        assert_eq!(
            map_key_to_action(key(KeyCode::Char('A')), &state),
            Some(Action::FilterChar('A'))
        );
        assert_eq!(
            map_key_to_action(key(KeyCode::Char('a')), &state),
            Some(Action::FilterChar('a'))
        );

        state.filter_editing = false;
        state.modal = ModalState::ListForm {
            mode: gh_starry::app::ListFormMode::Create,
            name: String::new(),
            description: String::new(),
            is_private: false,
            focused_field: gh_starry::app::ListFormField::Name,
            validation_error: None,
        };
        assert_eq!(
            map_key_to_action(key(KeyCode::Char('R')), &state),
            Some(Action::ModalChar('R'))
        );
        assert_eq!(
            map_key_to_action(key(KeyCode::Char('r')), &state),
            Some(Action::ModalChar('r'))
        );
    }

    #[test]
    fn non_text_modals_are_case_insensitive_and_support_paging() {
        let mut state = AppState::new();
        state.modal = ModalState::Help { scroll: 0 };
        assert_eq!(
            map_key_to_action(key(KeyCode::Char('J')), &state),
            Some(Action::ModalMoveDown)
        );
        assert_eq!(
            map_key_to_action(key(KeyCode::Char('K')), &state),
            Some(Action::ModalMoveUp)
        );
        assert_eq!(
            map_key_to_action(key(KeyCode::PageDown), &state),
            Some(Action::ModalPageDown)
        );
        assert_eq!(
            map_key_to_action(
                KeyEvent::new(KeyCode::Char('d'), KeyModifiers::CONTROL),
                &state
            ),
            Some(Action::ModalPageDown)
        );
        assert_eq!(
            map_key_to_action(
                KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL),
                &state
            ),
            Some(Action::ModalPageUp)
        );
        assert_eq!(
            map_key_to_action(key(KeyCode::PageUp), &state),
            Some(Action::ModalPageUp)
        );

        // Main view Ctrl+d / Ctrl+u universal pagination
        let normal = AppState::new();
        assert_eq!(
            map_key_to_action(
                KeyEvent::new(KeyCode::Char('d'), KeyModifiers::CONTROL),
                &normal
            ),
            Some(Action::PageDown)
        );
        assert_eq!(
            map_key_to_action(
                KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL),
                &normal
            ),
            Some(Action::PageUp)
        );
        assert_eq!(
            map_key_to_action(key(KeyCode::Char('Q')), &state),
            Some(Action::ModalCancel)
        );
    }

    fn mouse_event(kind: MouseEventKind, column: u16, row: u16) -> MouseEvent {
        MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        }
    }

    #[test]
    fn mouse_workspace_click_scroll_and_ignored_gestures() {
        let state = AppState::new();
        let area = Rect::new(0, 0, 120, 30);
        let hit_map = LayoutHitMap::compute(area, &state);

        // Left-click Views row 1 -> SelectViewRow(1)
        assert_eq!(
            map_mouse_to_action(
                mouse_event(
                    MouseEventKind::Down(MouseButton::Left),
                    hit_map.views_area.x,
                    hit_map.views_area.y + 1
                ),
                area,
                &state
            ),
            Some(Action::SelectViewRow(1))
        );

        // Left-click Repos row 2 -> SelectRepoRow(2)
        assert_eq!(
            map_mouse_to_action(
                mouse_event(
                    MouseEventKind::Down(MouseButton::Left),
                    hit_map.repos_content.x,
                    hit_map.repos_content.y + 2
                ),
                area,
                &state
            ),
            Some(Action::SelectRepoRow(2))
        );

        // Wheel scroll over Lists and Repos
        assert_eq!(
            map_mouse_to_action(
                mouse_event(
                    MouseEventKind::ScrollDown,
                    hit_map.lists_content.x,
                    hit_map.lists_content.y
                ),
                area,
                &state
            ),
            Some(Action::ScrollLists { delta: 1 })
        );
        assert_eq!(
            map_mouse_to_action(
                mouse_event(
                    MouseEventKind::ScrollUp,
                    hit_map.repos_content.x,
                    hit_map.repos_content.y
                ),
                area,
                &state
            ),
            Some(Action::ScrollRepos { delta: -1 })
        );

        // Ignored gestures: Moved, Drag, Up, Right-click
        for kind in [
            MouseEventKind::Moved,
            MouseEventKind::Drag(MouseButton::Left),
            MouseEventKind::Up(MouseButton::Left),
            MouseEventKind::Down(MouseButton::Right),
        ] {
            assert_eq!(
                map_mouse_to_action(
                    mouse_event(kind, hit_map.repos_content.x, hit_map.repos_content.y),
                    area,
                    &state
                ),
                None
            );
        }
    }

    #[test]
    fn mouse_modal_isolation_item_click_scroll_and_backdrop_guardrails() {
        let area = Rect::new(0, 0, 100, 30);

        // Non-blocking modal (SortPicker): backdrop dismisses, item click selects, wheel scrolls
        let mut state = AppState::new();
        state.modal = ModalState::SortPicker { selected: 0 };
        let hit_map = LayoutHitMap::compute(area, &state);
        assert_eq!(
            map_mouse_to_action(
                mouse_event(MouseEventKind::Down(MouseButton::Left), 1, 2),
                area,
                &state
            ),
            Some(Action::ModalCancel)
        );
        assert!(hit_map.modal_content.is_some());
        if let Some(content) = hit_map.modal_content {
            assert_eq!(
                map_mouse_to_action(
                    mouse_event(
                        MouseEventKind::Down(MouseButton::Left),
                        content.x,
                        content.y + 1
                    ),
                    area,
                    &state
                ),
                Some(Action::ModalClickItem(1))
            );
            assert_eq!(
                map_mouse_to_action(
                    mouse_event(MouseEventKind::ScrollDown, content.x, content.y),
                    area,
                    &state
                ),
                Some(Action::ModalScroll { delta: 1 })
            );
        }

        // Guarded destructive/blocking modals ignore backdrop clicks
        for guarded in [
            ModalState::ConfirmDeleteList {
                list_id: "L1".to_owned(),
                list_name: "Rust".to_owned(),
                repo_count: 2,
            },
            ModalState::ConfirmQuit {
                dirty_count: 1,
                active_sync: false,
                active_push: false,
            },
            ModalState::AccountAuth {
                input: String::new(),
                is_onboarding: true,
                validating: false,
                dirty_warning: None,
                error: None,
            },
        ] {
            state.modal = guarded;
            assert_eq!(
                map_mouse_to_action(
                    mouse_event(MouseEventKind::Down(MouseButton::Left), 1, 2),
                    area,
                    &state
                ),
                None
            );
        }
    }
}

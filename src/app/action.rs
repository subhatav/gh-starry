use crate::app::state::PushProgress;
use crate::domain::{RateLimit, StarList, SyncProgress, SyncSnapshot};

/// User and asynchronous system actions processed by the pure `update` function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    MoveDown,
    MoveUp,
    PageDown,
    PageUp,
    FocusLists,
    FocusRepos,
    ToggleFocus,
    ResizeSidebarShrink,
    ResizeSidebarGrow,
    ResizeModalGrow,
    ResizeModalShrink,
    ResizeModalReset,
    ViewportResized {
        terminal_width: u16,
        terminal_height: u16,
        lists_page_size: usize,
        repos_page_size: usize,
    },
    OpenRepoDetail,
    Tick,
    Refresh,
    SyncProgress(SyncProgress),
    SyncSucceeded(SyncSnapshot),
    SyncFailed(String),
    ToggleMultiSelect,
    ClearMultiSelect,
    OpenCreateListModal,
    OpenEditListModal,
    OpenDeleteListModal,
    OpenManageListsModal,
    OpenSortPicker,
    ReverseOrder,
    MoveRepoDown,
    MoveRepoUp,
    UndoOrder,
    OpenPushConfirm,
    StartFilter,
    FilterChar(char),
    FilterBackspace,
    FilterConfirm,
    ClearFilter,
    OpenExportModal,
    ExportToggleScope,
    ExportToggleFormat,
    ExportCompleted(Result<String, String>),
    OpenSelectedInBrowser,
    BrowserOpenCompleted(Result<String, String>),
    OpenAccountModal,
    AccountAuthSucceeded {
        login: String,
    },
    AccountAuthFailed(String),
    ToggleHelp,
    ModalChar(char),
    ModalBackspace,
    ModalMoveDown,
    ModalMoveUp,
    ModalPageDown,
    ModalPageUp,
    ModalNextField,
    ModalPrevField,
    ModalToggle,
    ModalConfirm,
    ModalCancel,
    ListCreated(StarList),
    ListUpdated(StarList),
    ListDeleted(String),
    BatchMembershipsCompleted {
        updated: Vec<(String, Vec<String>)>,
        error: Option<String>,
    },
    PushProgressUpdate(PushProgress),
    PushCompleted {
        list_id: String,
        moved: usize,
        total: usize,
        refreshed_repo_ids: Option<Vec<String>>,
        rate_limit: Option<RateLimit>,
        error: Option<String>,
    },
    MutationFailed(String),
    Quit,
}

/// Side effects requested by pure state transitions, executed by the async runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    FetchAll,
    CreateList {
        name: String,
    },
    UpdateList {
        list_id: String,
        name: String,
        description: Option<String>,
        is_private: bool,
    },
    DeleteList {
        list_id: String,
    },
    UpdateRepoMemberships {
        updates: Vec<(String, Vec<String>)>,
    },
    PushListOrder {
        list_id: String,
        list_name: String,
        /// `(repo_id, name_with_owner, other_list_ids_without_target)`
        moves: Vec<(String, String, Vec<String>)>,
        delay_ms: u64,
    },
    ExportToFile {
        path: String,
        content: String,
    },
    OpenInBrowser {
        url: String,
    },
    ValidateAndSwitchToken {
        token: String,
    },
}

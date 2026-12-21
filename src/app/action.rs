use crate::domain::{StarList, SyncSnapshot};

/// User and asynchronous system actions processed by the pure `update` function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    MoveDown,
    MoveUp,
    FocusLists,
    FocusRepos,
    ToggleFocus,
    Refresh,
    SyncSucceeded(SyncSnapshot),
    SyncFailed(String),
    ToggleMultiSelect,
    ClearMultiSelect,
    OpenCreateListModal,
    OpenRenameListModal,
    OpenDeleteListModal,
    OpenManageListsModal,
    ModalChar(char),
    ModalBackspace,
    ModalMoveDown,
    ModalMoveUp,
    ModalToggle,
    ModalConfirm,
    ModalCancel,
    ListCreated(StarList),
    ListRenamed(StarList),
    ListDeleted(String),
    BatchMembershipsCompleted {
        updated: Vec<(String, Vec<String>)>,
        error: Option<String>,
    },
    MutationFailed(String),
    Quit,
}

/// Side effects requested by pure state transitions, executed by the async runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    FetchAll,
    CreateList { name: String },
    RenameList { list_id: String, name: String },
    DeleteList { list_id: String },
    UpdateRepoMemberships { updates: Vec<(String, Vec<String>)> },
}

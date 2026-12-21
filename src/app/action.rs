use crate::domain::SyncSnapshot;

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
    Quit,
}

/// Side effects requested by pure state transitions, executed by the async runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    FetchAll,
}

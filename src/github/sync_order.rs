use std::time::Duration;

use tokio::sync::mpsc;

use crate::app::{Action, PushProgress};
use crate::github::GitHubClient;

/// Executes a minimal-diff reorder push sequentially with conservative pacing, strictly preserving
/// all other Star Lists each repository belongs to, streaming live progress, and performing a fast
/// targeted single-list re-fetch on completion or mid-push failure.
pub async fn execute_reorder_push(
    client: GitHubClient,
    list_id: String,
    list_name: String,
    moves: Vec<(String, String, Vec<String>)>,
    delay_ms: u64,
    tx: mpsc::UnboundedSender<Action>,
) {
    let total = moves.len();
    let delay = Duration::from_millis(delay_ms);
    let mut completed_count = 0_usize;
    let mut failure: Option<String> = None;

    for (repo_id, repo_name, other_list_ids) in moves {
        let _ = tx.send(Action::PushProgressUpdate(PushProgress {
            list_id: list_id.clone(),
            list_name: list_name.clone(),
            completed: completed_count,
            total,
            current_repo: repo_name.clone(),
        }));

        // 1. Remove from target list while strictly preserving all other Star Lists.
        if let Err(err) = client
            .update_user_lists_for_item(&repo_id, &other_list_ids)
            .await
        {
            failure = Some(err.to_string());
            break;
        }
        tokio::time::sleep(delay).await;

        // 2. Re-add to target list while strictly preserving all other Star Lists.
        let mut restored = other_list_ids;
        restored.push(list_id.clone());
        if let Err(err) = client.update_user_lists_for_item(&repo_id, &restored).await {
            failure = Some(err.to_string());
            break;
        }
        tokio::time::sleep(delay).await;

        completed_count += 1;
        let _ = tx.send(Action::PushProgressUpdate(PushProgress {
            list_id: list_id.clone(),
            list_name: list_name.clone(),
            completed: completed_count,
            total,
            current_repo: repo_name,
        }));
    }

    // Fast targeted re-fetch of only the mutated Star List so TUI state always matches GitHub.com.
    let (refreshed_repo_ids, rate_limit) = match client.fetch_single_list_items(&list_id).await {
        Ok((ids, rl)) => (Some(ids), rl),
        Err(_) => (None, None),
    };

    let _ = tx.send(Action::PushCompleted {
        list_id,
        moved: completed_count,
        total,
        refreshed_repo_ids,
        rate_limit,
        error: failure,
    });
}

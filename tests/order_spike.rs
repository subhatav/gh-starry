use std::time::Duration;

use anyhow::{Context, Result, bail};
use gh_starry::github::{GitHubClient, resolve_token};

/// Manual verification spike to empirically confirm:
/// 1. GitHub.com Star List display order (LIFO vs FIFO) after sequential remove/re-add mutations.
/// 2. Minimum reliable pacing delay (100ms, 500ms, 1000ms) for deterministic ordering.
///
/// Run manually against a disposable test Star List containing at least 3 starred repositories:
/// ```sh
/// GH_STARRY_SPIKE_LIST="gh-starry-spike" cargo nextest run --test order_spike -- --ignored --nocapture
/// ```
#[tokio::test]
#[ignore = "manual live GitHub.com verification spike; requires GH_STARRY_SPIKE_LIST"]
async fn verify_star_list_order_and_pacing() -> Result<()> {
    let list_name = std::env::var("GH_STARRY_SPIKE_LIST")
        .context("set GH_STARRY_SPIKE_LIST to a disposable test Star List name")?;
    let token = resolve_token().context("failed to resolve GitHub token")?;
    let client = GitHubClient::new(&token).context("failed to build GitHubClient")?;

    let initial = client.fetch_all().await.context("initial fetch failed")?;
    let target_list = initial
        .lists
        .iter()
        .find(|list| list.name == list_name)
        .with_context(|| format!("Star List `{list_name}` not found"))?;

    if target_list.repo_ids.len() < 3 {
        bail!(
            "Star List `{list_name}` must contain at least 3 repositories (found {})",
            target_list.repo_ids.len()
        );
    }

    let list_id = target_list.id.clone();
    let sample_repo_ids: Vec<String> = target_list.repo_ids.iter().take(3).cloned().collect();
    println!("Target list: {list_name} ({list_id})");
    println!("Initial order (first 3): {sample_repo_ids:?}");

    for delay_ms in [100_u64, 500_u64, 1000_u64] {
        println!("\n--- Testing pacing delay: {delay_ms}ms ---");
        let snapshot = client.fetch_all().await?;

        for repo_id in &sample_repo_ids {
            let other_lists: Vec<String> = snapshot
                .repos
                .iter()
                .find(|r| r.id == *repo_id)
                .map(|r| {
                    r.list_ids
                        .iter()
                        .filter(|id| **id != list_id)
                        .cloned()
                        .collect()
                })
                .unwrap_or_default();

            // 1. Remove from target list while strictly preserving all other lists.
            client
                .update_user_lists_for_item(repo_id, &other_lists)
                .await?;
            tokio::time::sleep(Duration::from_millis(delay_ms)).await;

            // 2. Re-add to target list while strictly preserving all other lists.
            let mut restored = other_lists;
            restored.push(list_id.clone());
            client
                .update_user_lists_for_item(repo_id, &restored)
                .await?;
            tokio::time::sleep(Duration::from_millis(delay_ms)).await;
        }

        let after = client.fetch_all().await?;
        let observed: Vec<String> = after
            .lists
            .iter()
            .find(|l| l.id == list_id)
            .map(|l| l.repo_ids.iter().take(3).cloned().collect())
            .unwrap_or_default();
        println!("Applied sequence: {sample_repo_ids:?}");
        println!("Observed GraphQL order: {observed:?}");
    }

    Ok(())
}

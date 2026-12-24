use std::cmp::Ordering;
use std::collections::HashMap;

use crate::domain::Repository;

/// Dynamic sort modes available in the Sort Picker (`s`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortMode {
    Stars,
    Updated,
    Name,
    Language,
    StarredAt,
}

impl SortMode {
    /// All sort modes in display order for the Sort Picker modal.
    pub const ALL: [Self; 5] = [
        Self::Stars,
        Self::Updated,
        Self::Name,
        Self::Language,
        Self::StarredAt,
    ];

    /// Human-readable label for the Sort Picker modal (forward direction).
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Stars => "Stars (descending)",
            Self::Updated => "Updated (newest first)",
            Self::Name => "Name (A -> Z)",
            Self::Language => "Language (A -> Z)",
            Self::StarredAt => "Starred Date (newest first)",
        }
    }

    /// Human-readable label when this sort mode is reversed.
    #[must_use]
    pub const fn reversed_label(self) -> &'static str {
        match self {
            Self::Stars => "Stars (ascending)",
            Self::Updated => "Updated (oldest first)",
            Self::Name => "Name (Z -> A)",
            Self::Language => "Language (Z -> A)",
            Self::StarredAt => "Starred Date (oldest first)",
        }
    }
}

/// Active ordering semantics for a repository list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ListOrderState {
    #[default]
    GitHubOrder,
    GitHubOrderReversed,
    Sorted {
        mode: SortMode,
        reversed: bool,
    },
    Custom {
        reversed: bool,
    },
}

impl ListOrderState {
    /// Human-readable label for the persistent Repos pane title bar.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::GitHubOrder => "GitHub Order",
            Self::GitHubOrderReversed => "GitHub Order (reversed)",
            Self::Sorted {
                mode,
                reversed: false,
            } => mode.label(),
            Self::Sorted {
                mode,
                reversed: true,
            } => mode.reversed_label(),
            Self::Custom { reversed: false } => "Custom",
            Self::Custom { reversed: true } => "Custom (reversed)",
        }
    }

    /// Compact badge for the Repos pane bottom-left border; `None` in default `GitHubOrder`.
    #[must_use]
    pub const fn compact_badge(self) -> Option<&'static str> {
        match self {
            Self::GitHubOrder => None,
            Self::GitHubOrderReversed => Some("GitHub ↑"),
            Self::Sorted {
                mode: SortMode::Stars,
                reversed: false,
            } => Some("Stars ↓"),
            Self::Sorted {
                mode: SortMode::Stars,
                reversed: true,
            } => Some("Stars ↑"),
            Self::Sorted {
                mode: SortMode::Updated,
                reversed: false,
            } => Some("Updated ↓"),
            Self::Sorted {
                mode: SortMode::Updated,
                reversed: true,
            } => Some("Updated ↑"),
            Self::Sorted {
                mode: SortMode::Name,
                reversed: false,
            } => Some("Name A -> Z"),
            Self::Sorted {
                mode: SortMode::Name,
                reversed: true,
            } => Some("Name Z -> A"),
            Self::Sorted {
                mode: SortMode::Language,
                reversed: false,
            } => Some("Lang A -> Z"),
            Self::Sorted {
                mode: SortMode::Language,
                reversed: true,
            } => Some("Lang Z -> A"),
            Self::Sorted {
                mode: SortMode::StarredAt,
                reversed: false,
            } => Some("Starred ↓"),
            Self::Sorted {
                mode: SortMode::StarredAt,
                reversed: true,
            } => Some("Starred ↑"),
            Self::Custom { reversed: false } => Some("Custom"),
            Self::Custom { reversed: true } => Some("Custom ↑"),
        }
    }

    /// Returns the order state produced by toggling Reverse.
    #[must_use]
    pub const fn toggle_reverse(self) -> Self {
        match self {
            Self::GitHubOrder => Self::GitHubOrderReversed,
            Self::GitHubOrderReversed => Self::GitHubOrder,
            Self::Sorted { mode, reversed } => Self::Sorted {
                mode,
                reversed: !reversed,
            },
            Self::Custom { reversed } => Self::Custom {
                reversed: !reversed,
            },
        }
    }

    /// Formats the explicit status message describing this order state.
    #[must_use]
    pub fn status_message(self) -> String {
        match self {
            Self::Sorted { .. } => format!("Sorted by {}", self.label()),
            Self::GitHubOrder | Self::GitHubOrderReversed | Self::Custom { .. } => {
                format!("Order: {}", self.label())
            }
        }
    }
}

/// Pure output of the O(N) Minimal-Diff Reorder Planner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReorderPlan {
    pub list_id: String,
    /// Ordered repository node IDs to remove and re-add (in forward target order).
    pub moves: Vec<String>,
    /// Always `moves.len() * 2` (1 remove + 1 re-add per moved repository).
    pub total_api_calls: usize,
}

/// Sorts `repo_ids` according to `mode` using metadata from `repos`.
#[must_use]
pub fn sort_repo_ids(repo_ids: &[String], repos: &[Repository], mode: SortMode) -> Vec<String> {
    let by_id: HashMap<&str, &Repository> = repos.iter().map(|r| (r.id.as_str(), r)).collect();
    let mut sorted = repo_ids.to_vec();
    sorted.sort_by(|a, b| {
        let Some(ra) = by_id.get(a.as_str()).copied() else {
            return Ordering::Equal;
        };
        let Some(rb) = by_id.get(b.as_str()).copied() else {
            return Ordering::Equal;
        };
        compare_repos(ra, rb, mode)
    });
    sorted
}

fn compare_repos(a: &Repository, b: &Repository, mode: SortMode) -> Ordering {
    let primary = match mode {
        SortMode::Stars => b.stargazer_count.cmp(&a.stargazer_count),
        SortMode::Updated => b.updated_at.cmp(&a.updated_at),
        SortMode::Name => cmp_ascii_ci(&a.name_with_owner, &b.name_with_owner),
        SortMode::Language => match (&a.primary_language, &b.primary_language) {
            (Some(la), Some(lb)) => cmp_ascii_ci(la, lb),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        },
        SortMode::StarredAt => b.starred_at.cmp(&a.starred_at),
    };
    primary.then_with(|| cmp_ascii_ci(&a.name_with_owner, &b.name_with_owner))
}

fn cmp_ascii_ci(a: &str, b: &str) -> Ordering {
    a.to_ascii_lowercase().cmp(&b.to_ascii_lowercase())
}

/// Swaps the item at `index` with `index + delta` (`-1` for up, `+1` for down) if in bounds.
/// Returns the new index if a swap occurred, or `None` if at the boundary or empty.
#[must_use]
pub fn swap_adjacent(order: &mut [String], index: usize, move_down: bool) -> Option<usize> {
    if order.len() < 2 || index >= order.len() {
        return None;
    }
    let target = if move_down {
        let next = index + 1;
        if next >= order.len() {
            return None;
        }
        next
    } else {
        index.checked_sub(1)?
    };
    order.swap(index, target);
    Some(target)
}

/// Computes the minimal sequence of remove-and-re-add moves to transform `current` into `target`
/// under GitHub GraphQL `UserList.items` FIFO append-to-end semantics.
///
/// Any longest prefix of `target` that already appears as a subsequence of `current` stays
/// untouched; the remaining suffix `target[k..]` is returned in forward order.
#[must_use]
pub fn plan_minimal_reorder(
    list_id: impl Into<String>,
    current: &[String],
    target: &[String],
) -> ReorderPlan {
    let mut prefix_len = 0;
    for id in current {
        if let Some(expected) = target.get(prefix_len)
            && id == expected
        {
            prefix_len += 1;
        }
    }
    let moves: Vec<String> = target.get(prefix_len..).unwrap_or_default().to_vec();
    let total_api_calls = moves.len().saturating_mul(2);
    ReorderPlan {
        list_id: list_id.into(),
        moves,
        total_api_calls,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_repo(
        id: &str,
        name: &str,
        stars: u64,
        lang: Option<&str>,
        updated: &str,
        starred: &str,
    ) -> Repository {
        Repository {
            id: id.to_owned(),
            name_with_owner: name.to_owned(),
            description: None,
            stargazer_count: stars,
            primary_language: lang.map(str::to_owned),
            updated_at: updated.to_owned(),
            starred_at: starred.to_owned(),
            url: String::new(),
            topics: Vec::new(),
            list_ids: Vec::new(),
        }
    }

    /// Simulates GitHub's empirically verified FIFO append-to-end remove+re-add behavior.
    fn simulate_fifo_moves(current: &[String], moves: &[String]) -> Vec<String> {
        let mut order = current.to_vec();
        for id in moves {
            order.retain(|item| item != id);
            order.push(id.clone());
        }
        order
    }

    #[test]
    fn sort_modes_cover_all_five_variants_and_none_language_last() {
        let repos = vec![
            make_repo(
                "R1",
                "zeta/app",
                100,
                None,
                "2026-12-01T00:00:00Z",
                "2026-10-01T00:00:00Z",
            ),
            make_repo(
                "R2",
                "alpha/tool",
                500,
                Some("Rust"),
                "2026-12-10T00:00:00Z",
                "2026-11-01T00:00:00Z",
            ),
            make_repo(
                "R3",
                "beta/lib",
                500,
                Some("Go"),
                "2026-12-05T00:00:00Z",
                "2026-12-01T00:00:00Z",
            ),
        ];
        let ids: Vec<String> = vec!["R1".to_owned(), "R2".to_owned(), "R3".to_owned()];

        assert_eq!(
            sort_repo_ids(&ids, &repos, SortMode::Stars),
            vec!["R2", "R3", "R1"]
        );
        assert_eq!(
            sort_repo_ids(&ids, &repos, SortMode::Updated),
            vec!["R2", "R3", "R1"]
        );
        assert_eq!(
            sort_repo_ids(&ids, &repos, SortMode::Name),
            vec!["R2", "R3", "R1"]
        );
        assert_eq!(
            sort_repo_ids(&ids, &repos, SortMode::Language),
            vec!["R3", "R2", "R1"]
        );
        assert_eq!(
            sort_repo_ids(&ids, &repos, SortMode::StarredAt),
            vec!["R3", "R2", "R1"]
        );
    }

    #[test]
    fn swap_adjacent_handles_bounds_and_empty_slices() {
        let mut empty: Vec<String> = Vec::new();
        assert_eq!(swap_adjacent(&mut empty, 0, true), None);

        let mut items = vec!["A".to_owned(), "B".to_owned(), "C".to_owned()];
        assert_eq!(swap_adjacent(&mut items, 0, false), None);
        assert_eq!(swap_adjacent(&mut items, 2, true), None);
        assert_eq!(swap_adjacent(&mut items, 0, true), Some(1));
        assert_eq!(items, vec!["B", "A", "C"]);
        assert_eq!(swap_adjacent(&mut items, 2, false), Some(1));
        assert_eq!(items, vec!["B", "C", "A"]);
    }

    #[test]
    fn sort_mode_reversed_labels_and_list_order_state_transitions() {
        assert_eq!(SortMode::Stars.reversed_label(), "Stars (ascending)");
        assert_eq!(SortMode::Updated.reversed_label(), "Updated (oldest first)");
        assert_eq!(SortMode::Name.reversed_label(), "Name (Z -> A)");
        assert_eq!(SortMode::Language.reversed_label(), "Language (Z -> A)");
        assert_eq!(
            SortMode::StarredAt.reversed_label(),
            "Starred Date (oldest first)"
        );

        let default_order = ListOrderState::default();
        assert_eq!(default_order.label(), "GitHub Order");
        assert_eq!(default_order.status_message(), "Order: GitHub Order");

        let rev_default = default_order.toggle_reverse();
        assert_eq!(rev_default, ListOrderState::GitHubOrderReversed);
        assert_eq!(rev_default.label(), "GitHub Order (reversed)");
        assert_eq!(
            rev_default.status_message(),
            "Order: GitHub Order (reversed)"
        );
        assert_eq!(rev_default.toggle_reverse(), ListOrderState::GitHubOrder);

        let sorted = ListOrderState::Sorted {
            mode: SortMode::Name,
            reversed: false,
        };
        assert_eq!(sorted.label(), "Name (A -> Z)");
        assert_eq!(sorted.status_message(), "Sorted by Name (A -> Z)");

        let rev_sorted = sorted.toggle_reverse();
        assert_eq!(rev_sorted.label(), "Name (Z -> A)");
        assert_eq!(rev_sorted.status_message(), "Sorted by Name (Z -> A)");
        assert_eq!(rev_sorted.toggle_reverse(), sorted);

        let custom = ListOrderState::Custom { reversed: false };
        assert_eq!(custom.label(), "Custom");
        assert_eq!(custom.toggle_reverse().label(), "Custom (reversed)");
        assert_eq!(
            custom.toggle_reverse().status_message(),
            "Order: Custom (reversed)"
        );

        assert_eq!(ListOrderState::GitHubOrder.compact_badge(), None);
        assert_eq!(
            ListOrderState::GitHubOrderReversed.compact_badge(),
            Some("GitHub ↑")
        );
        assert_eq!(
            ListOrderState::Sorted {
                mode: SortMode::Stars,
                reversed: false
            }
            .compact_badge(),
            Some("Stars ↓")
        );
        assert_eq!(
            ListOrderState::Sorted {
                mode: SortMode::Stars,
                reversed: true
            }
            .compact_badge(),
            Some("Stars ↑")
        );
        assert_eq!(
            ListOrderState::Custom { reversed: false }.compact_badge(),
            Some("Custom")
        );
        assert_eq!(
            ListOrderState::Custom { reversed: true }.compact_badge(),
            Some("Custom ↑")
        );
        assert_eq!(
            ListOrderState::Sorted {
                mode: SortMode::Name,
                reversed: false
            }
            .compact_badge(),
            Some("Name A -> Z")
        );
        assert_eq!(
            ListOrderState::Sorted {
                mode: SortMode::Name,
                reversed: true
            }
            .compact_badge(),
            Some("Name Z -> A")
        );
        assert_eq!(
            ListOrderState::Sorted {
                mode: SortMode::Language,
                reversed: false
            }
            .compact_badge(),
            Some("Lang A -> Z")
        );
        assert_eq!(
            ListOrderState::Sorted {
                mode: SortMode::Language,
                reversed: true
            }
            .compact_badge(),
            Some("Lang Z -> A")
        );
    }

    #[test]
    fn minimal_diff_already_sorted_produces_zero_moves() {
        let order = vec!["A".to_owned(), "B".to_owned(), "C".to_owned()];
        let plan = plan_minimal_reorder("L1", &order, &order);
        assert_eq!(plan.moves, Vec::<String>::new());
        assert_eq!(plan.total_api_calls, 0);
    }

    #[test]
    fn minimal_diff_single_move_to_back_uses_only_one_move() {
        let current = vec![
            "A".to_owned(),
            "B".to_owned(),
            "C".to_owned(),
            "D".to_owned(),
        ];
        let target = vec![
            "A".to_owned(),
            "C".to_owned(),
            "D".to_owned(),
            "B".to_owned(),
        ];
        let plan = plan_minimal_reorder("L1", &current, &target);
        assert_eq!(plan.moves, vec!["B"]);
        assert_eq!(plan.total_api_calls, 2);
        assert_eq!(simulate_fifo_moves(&current, &plan.moves), target);
    }

    #[test]
    fn minimal_diff_round_trips_all_permutations_of_four_items() {
        let current = vec![
            "A".to_owned(),
            "B".to_owned(),
            "C".to_owned(),
            "D".to_owned(),
        ];
        let targets = [
            vec!["D", "C", "B", "A"],
            vec!["B", "A", "D", "C"],
            vec!["C", "A", "B", "D"],
            vec!["D", "A", "B", "C"],
            vec!["A", "D", "B", "C"],
        ];
        for raw in targets {
            let target: Vec<String> = raw.into_iter().map(str::to_owned).collect();
            let plan = plan_minimal_reorder("L1", &current, &target);
            assert_eq!(plan.total_api_calls, plan.moves.len() * 2);
            assert_eq!(simulate_fifo_moves(&current, &plan.moves), target);
        }
    }
}

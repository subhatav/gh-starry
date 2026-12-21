use crate::domain::Repository;

/// Returns `true` if `repo` matches `query` across `name_with_owner`, `description`, `topics`,
/// and `primary_language`.
///
/// Every whitespace-separated token in `query` must match at least one field either as a
/// case-insensitive substring or as an ordered case-insensitive character subsequence.
#[must_use]
pub fn matches_filter(repo: &Repository, query: &str) -> bool {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return true;
    }

    let name = repo.name_with_owner.to_ascii_lowercase();
    let desc = repo
        .description
        .as_deref()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let lang = repo
        .primary_language
        .as_deref()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let topics: Vec<String> = repo.topics.iter().map(|t| t.to_ascii_lowercase()).collect();

    trimmed.split_whitespace().all(|raw_token| {
        let token = raw_token.to_ascii_lowercase();
        field_matches(&name, &token)
            || field_matches(&desc, &token)
            || field_matches(&lang, &token)
            || topics.iter().any(|topic| field_matches(topic, &token))
    })
}

fn field_matches(haystack: &str, needle: &str) -> bool {
    if haystack.is_empty() {
        return false;
    }
    if haystack.contains(needle) {
        return true;
    }
    let mut needle_chars = needle.chars();
    let Some(mut target) = needle_chars.next() else {
        return true;
    };
    for ch in haystack.chars() {
        if ch == target {
            match needle_chars.next() {
                Some(next) => target = next,
                None => return true,
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_repo() -> Repository {
        Repository {
            id: "R1".to_owned(),
            name_with_owner: "ratatui/ratatui".to_owned(),
            description: Some("A Rust crate for cooking up terminal user interfaces".to_owned()),
            stargazer_count: 12_400,
            primary_language: Some("Rust".to_owned()),
            updated_at: "2026-12-18T00:00:00Z".to_owned(),
            starred_at: "2026-12-01T00:00:00Z".to_owned(),
            url: "https://github.com/ratatui/ratatui".to_owned(),
            topics: vec!["tui".to_owned(), "terminal".to_owned(), "cli".to_owned()],
            list_ids: Vec::new(),
        }
    }

    #[test]
    fn empty_query_matches_everything() {
        let repo = sample_repo();
        assert!(matches_filter(&repo, ""));
        assert!(matches_filter(&repo, "   "));
    }

    #[test]
    fn matches_across_name_description_topics_and_language() {
        let repo = sample_repo();
        assert!(matches_filter(&repo, "ratatui"));
        assert!(matches_filter(&repo, "cooking"));
        assert!(matches_filter(&repo, "tui"));
        assert!(matches_filter(&repo, "rust"));
        assert!(matches_filter(&repo, "rust tui"));
        assert!(matches_filter(&repo, "rtui")); // subsequence of ratatui
        assert!(!matches_filter(&repo, "python"));
        assert!(!matches_filter(&repo, "rust python"));
    }
}

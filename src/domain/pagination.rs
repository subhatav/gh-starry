/// Pure computed pagination metadata for any scrollable pane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaginationInfo {
    /// 1-based current page (`0` when `total_items == 0`).
    pub current_page: usize,
    /// Total pages (`0` when `total_items == 0`).
    pub total_pages: usize,
    /// Number of visible rows per page (always `>= 1`).
    pub page_size: usize,
    /// 1-based index of the first visible item on the current page (`0` when empty).
    pub range_start: usize,
    /// 1-based inclusive index of the last visible item on the current page (`0` when empty).
    pub range_end: usize,
    /// Total items in the pane.
    pub total_items: usize,
}

/// Computes pagination metadata from total item count, currently selected 0-based index,
/// and the pane's actual visible row height.
///
/// Guarantees zero division-by-zero and zero panics for any inputs.
#[must_use]
pub fn compute_pagination(
    total_items: usize,
    selected_index: usize,
    visible_rows: usize,
) -> PaginationInfo {
    let page_size = visible_rows.max(1);
    if total_items == 0 {
        return PaginationInfo {
            current_page: 0,
            total_pages: 0,
            page_size,
            range_start: 0,
            range_end: 0,
            total_items: 0,
        };
    }

    let clamped_selected = selected_index.min(total_items - 1);
    let total_pages = total_items.div_ceil(page_size);
    let page_zero = clamped_selected / page_size;
    let current_page = page_zero + 1;
    let start_zero = page_zero.saturating_mul(page_size);
    let end_exclusive = start_zero.saturating_add(page_size).min(total_items);

    PaginationInfo {
        current_page,
        total_pages,
        page_size,
        range_start: start_zero + 1,
        range_end: end_exclusive,
        total_items,
    }
}

/// Formats a clean border page/range indicator that gracefully abbreviates for narrow panes.
///
/// - Empty (`total_items == 0`): returns `None`.
/// - Single page (`total_pages == 1`): `"1-8 of 8"` (or `"8"` if narrow).
/// - Multi-page (`total_pages > 1`): `"Page 1/4 · 1-25 of 92"` -> `"P1/4 · 1-25/92"` -> `"P1/4"` -> `"1/4"`.
#[must_use]
pub fn format_page_indicator(info: &PaginationInfo, max_width: usize) -> Option<String> {
    if info.total_items == 0 || max_width < 3 {
        return None;
    }

    if info.total_pages <= 1 {
        let full = format!(
            "{}-{} of {}",
            info.range_start, info.range_end, info.total_items
        );
        if full.chars().count() <= max_width {
            return Some(full);
        }
        let compact = format!("{}", info.total_items);
        return (compact.chars().count() <= max_width).then_some(compact);
    }

    let candidates = [
        format!(
            "Page {}/{} · {}-{} of {}",
            info.current_page, info.total_pages, info.range_start, info.range_end, info.total_items
        ),
        format!(
            "P{}/{} · {}-{}/{}",
            info.current_page, info.total_pages, info.range_start, info.range_end, info.total_items
        ),
        format!("P{}/{}", info.current_page, info.total_pages),
        format!("{}/{}", info.current_page, info.total_pages),
    ];

    candidates
        .into_iter()
        .find(|s| s.chars().count() <= max_width)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_items_returns_zeroed_info_and_none_indicator() {
        let info = compute_pagination(0, 0, 25);
        assert_eq!(
            info,
            PaginationInfo {
                current_page: 0,
                total_pages: 0,
                page_size: 25,
                range_start: 0,
                range_end: 0,
                total_items: 0,
            }
        );
        assert_eq!(format_page_indicator(&info, 40), None);
    }

    #[test]
    fn zero_visible_rows_clamps_page_size_to_one() {
        let info = compute_pagination(5, 2, 0);
        assert_eq!(info.page_size, 1);
        assert_eq!(info.total_pages, 5);
        assert_eq!(info.current_page, 3);
        assert_eq!(info.range_start, 3);
        assert_eq!(info.range_end, 3);
    }

    #[test]
    fn single_page_formats_concisely() {
        let info = compute_pagination(8, 3, 25);
        assert_eq!(info.current_page, 1);
        assert_eq!(info.total_pages, 1);
        assert_eq!(info.range_start, 1);
        assert_eq!(info.range_end, 8);
        assert_eq!(
            format_page_indicator(&info, 40).as_deref(),
            Some("1-8 of 8")
        );
    }

    #[test]
    fn multi_page_calculates_exact_ranges() {
        let p1 = compute_pagination(92, 0, 25);
        assert_eq!(p1.current_page, 1);
        assert_eq!(p1.total_pages, 4);
        assert_eq!(p1.range_start, 1);
        assert_eq!(p1.range_end, 25);
        assert_eq!(
            format_page_indicator(&p1, 40).as_deref(),
            Some("Page 1/4 · 1-25 of 92")
        );

        let p2 = compute_pagination(92, 25, 25);
        assert_eq!(p2.current_page, 2);
        assert_eq!(p2.range_start, 26);
        assert_eq!(p2.range_end, 50);

        let p4 = compute_pagination(92, 91, 25);
        assert_eq!(p4.current_page, 4);
        assert_eq!(p4.range_start, 76);
        assert_eq!(p4.range_end, 92);
        assert_eq!(
            format_page_indicator(&p4, 40).as_deref(),
            Some("Page 4/4 · 76-92 of 92")
        );
    }

    #[test]
    fn out_of_bounds_selection_clamps_to_last_page() {
        let info = compute_pagination(10, 999, 4);
        assert_eq!(info.current_page, 3);
        assert_eq!(info.total_pages, 3);
        assert_eq!(info.range_start, 9);
        assert_eq!(info.range_end, 10);
    }

    #[test]
    fn narrow_width_abbreviates_gracefully() {
        let info = compute_pagination(92, 0, 25);
        assert_eq!(
            format_page_indicator(&info, 16).as_deref(),
            Some("P1/4 · 1-25/92")
        );
        assert_eq!(format_page_indicator(&info, 6).as_deref(), Some("P1/4"));
        assert_eq!(format_page_indicator(&info, 3).as_deref(), Some("1/4"));
        assert_eq!(format_page_indicator(&info, 2), None);
    }
}

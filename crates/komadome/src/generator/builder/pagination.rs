//! Pagination series construction shared by the work / wip-work / list-inp / whatsnew
//! index builders.
//!
//! The page series matches the Ruby Pagy gem's `series` algorithm (size=13, ends=true)
//! so the generated `<nav>` page links line up with the legacy Rails output. The actual
//! `<nav>` HTML is rendered template-side (see `templates/indexes/works.ntzr` and the
//! whatsnew templates); this module only produces the structured data they consume.

use serde::Serialize;

use crate::data::models::Pagination;

/// Number of works/entries per index page. Single source of truth for both the
/// row-number offset in the builders and the page-series math here.
pub const PAGE_SIZE: usize = 50;

/// The paging fields every index page context carries.
///
/// The templates read the ones they need: `has_prev` / `has_next` and `prev_page` / `next_page`
/// for the previous and next links, `has_pagination` to show the pager at all, and `pagination`
/// for the page numbers. Contexts embed it with `#[serde(flatten)]`.
#[derive(Serialize)]
pub struct PageNav {
    page: usize,
    total_pages: usize,
    has_prev: bool,
    has_next: bool,
    has_pagination: bool,
    prev_page: Option<usize>,
    next_page: Option<usize>,
    pagination: Vec<PageLink>,
}

impl From<&Pagination> for PageNav {
    fn from(pg: &Pagination) -> Self {
        PageNav {
            page: pg.page,
            total_pages: pg.total_pages,
            has_prev: pg.has_prev(),
            has_next: pg.has_next(),
            has_pagination: pg.has_pagination(),
            prev_page: prev_page(pg.page),
            next_page: next_page(pg.page, pg.total_pages),
            pagination: build_pagination(pg.page, pg.total_pages),
        }
    }
}

/// The 1-origin row number of the `index`-th (0-based) entry of the page.
pub fn entry_row_number(pagination: &Pagination, index: usize) -> usize {
    (pagination.page - 1) * PAGE_SIZE + index + 1
}

/// Previous page number, or `None` on the first page.
fn prev_page(page: usize) -> Option<usize> {
    (page > 1).then(|| page - 1)
}

/// Next page number, or `None` on the last page.
fn next_page(page: usize, total_pages: usize) -> Option<usize> {
    (page < total_pages).then(|| page + 1)
}

/// Build pagination series matching Pagy's series method with size=13 and ends=true.
///
/// This replicates the Ruby Pagy gem's series algorithm:
/// - If total <= size, show all pages
/// - Otherwise, show `size` consecutive pages centered on current, with first/last pages
///   and gaps when ends=true and size >= 7
pub fn build_pagination(current: usize, total: usize) -> Vec<PageLink> {
    build_pagination_series(current, total, 13)
        .iter()
        .map(PageItem::to_link)
        .collect()
}

#[derive(Debug, Clone)]
enum PageItem {
    Page(usize),
    Current(usize),
    Gap,
}

/// One entry of the page series, as the templates read it (`pagination` in the
/// contracts): a page number, the current page, or a gap (`page` is null).
#[derive(Debug, Serialize)]
pub struct PageLink {
    pub page: Option<usize>,
    pub is_current: bool,
    pub is_gap: bool,
}

impl PageItem {
    fn to_link(&self) -> PageLink {
        let (page, is_current, is_gap) = match *self {
            PageItem::Page(p) => (Some(p), false, false),
            PageItem::Current(p) => (Some(p), true, false),
            PageItem::Gap => (None, false, true),
        };
        PageLink {
            page,
            is_current,
            is_gap,
        }
    }
}

/// Build pagination series (internal, returns PageItem vec)
fn build_pagination_series(current: usize, total: usize, size: usize) -> Vec<PageItem> {
    if total == 0 || size == 0 {
        return vec![];
    }

    let mut series: Vec<PageItem> = Vec::new();

    if size >= total {
        for p in 1..=total {
            series.push(if p == current {
                PageItem::Current(p)
            } else {
                PageItem::Page(p)
            });
        }
    } else {
        let left = (size - 1) / 2;

        let start = if current <= left {
            1
        } else if current > total - size + left {
            total - size + 1
        } else {
            current - left
        };

        for p in start..start + size {
            series.push(if p == current {
                PageItem::Current(p)
            } else {
                PageItem::Page(p)
            });
        }

        if size >= 7 {
            series[0] = if current == 1 {
                PageItem::Current(1)
            } else {
                PageItem::Page(1)
            };
            if let PageItem::Page(p) | PageItem::Current(p) = series[1]
                && p != 2
            {
                series[1] = PageItem::Gap;
            }
            let last_idx = series.len() - 1;
            if let PageItem::Page(p) | PageItem::Current(p) = series[last_idx - 1]
                && p != total - 1
            {
                series[last_idx - 1] = PageItem::Gap;
            }
            series[last_idx] = if current == total {
                PageItem::Current(total)
            } else {
                PageItem::Page(total)
            };
        }
    }

    series
}

#[cfg(test)]
const LINK_CLASS: &str =
    "text-blue-700 hover:text-gray-100 hover:bg-blue-700 visited:text-purple-600 underline";

/// ページネーション nav の HTML を組み立てる Rails `PagyNav` 互換の参照実装。
///
/// 本番の描画は natsuzora テンプレート (`works.ntzr` / `whatsnew/*.ntzr`) 側が担う。
/// この関数はテンプレート出力がバイト単位で一致することを検証する **テスト用オラクル**
/// としてのみ残している (production からは呼ばれない)。
///
/// Generates the inner content of the `<nav>` element for pagination.
/// The `page_url_fn` closure takes a page number and returns the URL for that page.
#[cfg(test)]
pub fn build_pagination_nav_html(
    current: usize,
    total: usize,
    page_url_fn: impl Fn(usize) -> String,
) -> String {
    let series = build_pagination_series(current, total, 13);
    let mut parts = Vec::new();

    // Prev link
    if current > 1 {
        parts.push(format!(
            "  <a class=\"{}\" rel=\"prev\" aria-label=\"previous\" href=\"{}\">前の50件</a>",
            LINK_CLASS,
            page_url_fn(current - 1)
        ));
    } else {
        parts.push("  <span class=\"prev disabled\"><!-- 前の50件 --></span>".to_string());
    }

    parts.push("  <span class=\"px-1\">&nbsp;</span>".to_string());
    parts.push("  ページ:".to_string());

    // Page links
    for item in &series {
        match item {
            PageItem::Gap => {
                parts.push("  <span class=\"page gap\">&hellip;</span>".to_string());
            }
            PageItem::Current(p) => {
                parts.push(format!("  <span class=\"text-2xl\">{p}</span>"));
            }
            PageItem::Page(p) => {
                parts.push(format!(
                    "  <a class=\"{}\" href=\"{}\">{}</a>",
                    LINK_CLASS,
                    page_url_fn(*p),
                    p
                ));
            }
        }
    }

    // Next link
    if current < total {
        parts.push("  <span class=\"px-1\">&nbsp;</span>".to_string());
        parts.push(format!(
            "  <a class=\"{}\" rel=\"next\" aria-label=\"next\" href=\"{}\">次の50件</a>",
            LINK_CLASS,
            page_url_fn(current + 1)
        ));
    } else {
        parts.push("  <span class=\"next disabled\"><!-- 次の50件 --></span>".to_string());
    }

    parts.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper: extract page series as a string like Pagy's series output
    /// Page numbers as integers, current page as "N" (string), :gap as :gap
    fn series_to_string(pagination: &[PageLink]) -> String {
        pagination
            .iter()
            .map(|item| match (item.is_gap, item.is_current) {
                (true, _) => ":gap".to_string(),
                (false, true) => format!("\"{}\"", item.page.unwrap()),
                (false, false) => format!("{}", item.page.unwrap()),
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    #[test]
    fn test_pagination_all_pages_shown_when_total_lte_size() {
        // page=1, total=6 (size=13 >= 6): show all
        let result = build_pagination(1, 6);
        assert_eq!(series_to_string(&result), "\"1\", 2, 3, 4, 5, 6");

        // page=3, total=6
        let result = build_pagination(3, 6);
        assert_eq!(series_to_string(&result), "1, 2, \"3\", 4, 5, 6");
    }

    #[test]
    fn test_pagination_single_page() {
        let result = build_pagination(1, 1);
        assert_eq!(series_to_string(&result), "\"1\"");
    }

    #[test]
    fn test_pagination_exactly_13_pages() {
        let result = build_pagination(1, 13);
        assert_eq!(
            series_to_string(&result),
            "\"1\", 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13"
        );

        let result = build_pagination(7, 13);
        assert_eq!(
            series_to_string(&result),
            "1, 2, 3, 4, 5, 6, \"7\", 8, 9, 10, 11, 12, 13"
        );
    }

    #[test]
    fn test_pagination_beginning_pages() {
        // page=1, total=20: start at beginning
        let result = build_pagination(1, 20);
        assert_eq!(
            series_to_string(&result),
            "\"1\", 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, :gap, 20"
        );
    }

    #[test]
    fn test_pagination_middle_pages() {
        // page=10, total=20: intermediate
        let result = build_pagination(10, 20);
        assert_eq!(
            series_to_string(&result),
            "1, :gap, 6, 7, 8, 9, \"10\", 11, 12, 13, 14, :gap, 20"
        );
    }

    #[test]
    fn test_pagination_end_pages() {
        // page=20, total=20: end pages
        let result = build_pagination(20, 20);
        assert_eq!(
            series_to_string(&result),
            "1, :gap, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, \"20\""
        );
    }

    #[test]
    fn test_pagination_near_beginning() {
        // page=5, total=20
        // left=6, current=5 <= left=6, so start=1
        // series=[1,2,3,4,5,6,7,8,9,10,11,12,13]
        // After ends: [1,2,3,4,5,6,7,8,9,10,11,:gap,20]
        // Current=5: [1, 2, 3, 4, "5", 6, 7, 8, 9, 10, 11, :gap, 20]
        let result = build_pagination(5, 20);
        assert_eq!(
            series_to_string(&result),
            "1, 2, 3, 4, \"5\", 6, 7, 8, 9, 10, 11, :gap, 20"
        );
    }

    #[test]
    fn test_pagination_near_end() {
        // page=16, total=20
        // left=6, current=16 > total-size+left = 20-13+6 = 13, so end pages
        // start = 20 - 13 + 1 = 8
        // series = [8,9,10,11,12,13,14,15,16,17,18,19,20]
        // After ends: [1,:gap,10,11,12,13,14,15,16,17,18,19,20]
        // Current=16: [1,:gap,10,11,12,13,14,15,"16",17,18,19,20]
        let result = build_pagination(16, 20);
        assert_eq!(
            series_to_string(&result),
            "1, :gap, 10, 11, 12, 13, 14, 15, \"16\", 17, 18, 19, 20"
        );
    }

    #[test]
    fn test_pagination_14_pages() {
        // page=1, total=14: size=13 < 14
        // left=6, current=1 <= left=6, start=1
        // series=[1,2,3,4,5,6,7,8,9,10,11,12,13]
        // ends: series[0]=1, series[1]=2 (==2, no gap), series[-2]=12, 12!=13, gap!
        // series[-1]=14
        // Result: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, :gap, 14]
        // Wait but series[-2] is series[11]=12, and total-1=13, 12!=13 so gap
        let result = build_pagination(1, 14);
        assert_eq!(
            series_to_string(&result),
            "\"1\", 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, :gap, 14"
        );
    }

    #[test]
    fn page_nav_gives_every_context_the_same_paging_fields() {
        let first = serde_json::to_value(PageNav::from(&Pagination {
            page: 1,
            total_pages: 3,
        }))
        .unwrap();
        assert_eq!(first["page"], 1);
        assert_eq!(first["total_pages"], 3);
        assert_eq!(first["has_prev"], false);
        assert_eq!(first["has_next"], true);
        assert_eq!(first["has_pagination"], true);
        assert!(first["prev_page"].is_null());
        assert_eq!(first["next_page"], 2);
        assert_eq!(first["pagination"].as_array().unwrap().len(), 3);

        let only = serde_json::to_value(PageNav::from(&Pagination {
            page: 1,
            total_pages: 1,
        }))
        .unwrap();
        assert_eq!(only["has_pagination"], false);
        assert_eq!(only["has_next"], false);
    }

    #[test]
    fn entry_row_numbers_continue_across_pages() {
        let page = |page| Pagination {
            page,
            total_pages: 9,
        };
        assert_eq!(entry_row_number(&page(1), 0), 1);
        assert_eq!(entry_row_number(&page(1), 49), PAGE_SIZE);
        assert_eq!(entry_row_number(&page(3), 0), 2 * PAGE_SIZE + 1);
    }
}

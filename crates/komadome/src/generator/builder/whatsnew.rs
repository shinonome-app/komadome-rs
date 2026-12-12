use anyhow::Result;
use chrono::NaiveDate;
use serde::Serialize;
use serde_json::Value;

use crate::data::models::{WhatsnewData, WhatsnewEntry};
use crate::generator::site_paths;

use super::pagination::PageNav;

#[derive(Serialize)]
struct Entry<'a> {
    work_id: i64,
    title: &'a str,
    subtitle: &'a str,
    card_person_dir: String,
    author_text: &'a str,
    inputer_text: &'a str,
    proofreader_text: &'a str,
    translator_text: &'a str,
    started_on: &'a str,
    /// Only the index page marks recent entries; absent (not null) on the year page.
    #[serde(skip_serializing_if = "Option::is_none")]
    is_recent: Option<bool>,
}

#[derive(Serialize)]
struct YearLink {
    year: i32,
}

/// The data of the current-year page (`contracts/whatsnew/index.ntzc`).
#[derive(Serialize)]
struct WhatsnewIndexContext<'a> {
    page_title: &'static str,
    bgcolor: &'static str,
    current_year: i32,
    today: String,
    #[serde(flatten)]
    nav: PageNav,
    entries: Vec<Entry<'a>>,
    year_links: Vec<YearLink>,
}

/// The data of a past-year page (`contracts/whatsnew/year.ntzc`).
#[derive(Serialize)]
struct WhatsnewYearContext<'a> {
    page_title: String,
    bgcolor: &'static str,
    year: i32,
    today: String,
    #[serde(flatten)]
    nav: PageNav,
    entries: Vec<Entry<'a>>,
}

fn entry(e: &WhatsnewEntry, is_recent: Option<bool>) -> Result<Entry<'_>> {
    Ok(Entry {
        work_id: e.work_id,
        title: &e.title,
        subtitle: e.subtitle.as_deref().unwrap_or(""),
        card_person_dir: site_paths::card_dir(e.work_id, e.card_person_id)?,
        author_text: e.author_text.as_deref().unwrap_or(""),
        inputer_text: e.inputer_text.as_deref().unwrap_or(""),
        proofreader_text: e.proofreader_text.as_deref().unwrap_or(""),
        translator_text: e.translator_text.as_deref().unwrap_or(""),
        started_on: e.started_on.as_deref().unwrap_or(""),
        is_recent,
    })
}

/// Build whatsnew index page context (current year)
pub fn build_whatsnew_index_context(
    data: &WhatsnewData,
    today: &NaiveDate,
    year_links: &[i32],
) -> Result<Value> {
    let recent_cutoff = *today - chrono::Duration::days(7);

    let entries = data
        .entries
        .iter()
        .map(|e| {
            let is_recent = e.started_on.as_ref().is_some_and(|s| {
                NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok_and(|d| d >= recent_cutoff)
            });
            entry(e, Some(is_recent))
        })
        .collect::<Result<Vec<_>>>()?;

    Ok(serde_json::to_value(WhatsnewIndexContext {
        page_title: "新規公開作品 | 青空文庫",
        bgcolor: crate::tailwind::bgcolor::DEFAULT,
        current_year: chrono::Datelike::year(today),
        today: today.format("%Y.%m.%d").to_string(),
        nav: PageNav::from(&data.pagination),
        entries,
        year_links: year_links.iter().map(|&year| YearLink { year }).collect(),
    })?)
}

/// Build whatsnew year page context (past year)
pub fn build_whatsnew_year_context(data: &WhatsnewData, today: &NaiveDate) -> Result<Value> {
    let year = data.year.unwrap_or(0);

    Ok(serde_json::to_value(WhatsnewYearContext {
        page_title: format!("公開作品 {}年公開分 | 青空文庫", year),
        bgcolor: crate::tailwind::bgcolor::DEFAULT,
        year,
        today: today.format("%Y.%m.%d").to_string(),
        nav: PageNav::from(&data.pagination),
        entries: data
            .entries
            .iter()
            .map(|e| entry(e, None))
            .collect::<Result<_>>()?,
    })?)
}

#[cfg(test)]
mod tests {
    use super::super::pagination::build_pagination_nav_html;
    use super::*;
    use crate::data::models::Pagination;
    use crate::generator::templates::TemplateRegistry;
    use crate::test_support::manifest;

    fn fixture() -> WhatsnewData {
        let path = manifest("tests/fixtures/whatsnew_data.json");
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    /// The page-number `<nav>` of a rendered page (there is one above and one below the list).
    fn navs(html: &str) -> Vec<&str> {
        let nav = regex::Regex::new(r#"(?s)<nav aria-label="pager".*?</nav>"#).unwrap();
        nav.find_iter(html).map(|m| m.as_str()).collect()
    }

    fn expected_nav(current: usize, total: usize, url: impl Fn(usize) -> String) -> String {
        format!(
            "<nav aria-label=\"pager\" class=\"pagy_nav pagination\" role=\"navigation\">\n{}\n</nav>",
            build_pagination_nav_html(current, total, url)
        )
    }

    /// The pager of the real whatsnew templates (`templates/whatsnew/{index,year}.ntzr`) matches,
    /// byte for byte, the Rails `PagyNav` markup that `build_pagination_nav_html` reproduces, for
    /// the first, middle and last page, and for series with and without gaps.
    #[test]
    fn the_pager_of_the_templates_matches_the_legacy_markup() {
        let cases = [
            (1, 1),
            (1, 6),
            (3, 6),
            (2, 5),
            (1, 20),
            (10, 20),
            (20, 20),
            (5, 20),
            (16, 20),
            (1, 14),
        ];
        let templates = TemplateRegistry::load(&manifest("../../templates")).unwrap();
        let today = NaiveDate::from_ymd_opt(2024, 6, 15).unwrap();

        for (page, total_pages) in cases {
            let mut data = fixture();
            data.pagination = Pagination { page, total_pages };

            data.year = None;
            let ctx = build_whatsnew_index_context(&data, &today, &[]).unwrap();
            let html = templates.render("whatsnew/index", &ctx).unwrap();
            let expected = expected_nav(page, total_pages, |p| {
                format!("/index_pages/whatsnew{p}.html")
            });
            let found = navs(&html);
            assert!(
                !found.is_empty(),
                "no pager in whatsnew/index for {page}/{total_pages}"
            );
            for nav in found {
                assert_eq!(nav, expected, "index {page}/{total_pages}");
            }

            data.year = Some(2023);
            let ctx = build_whatsnew_year_context(&data, &today).unwrap();
            let html = templates.render("whatsnew/year", &ctx).unwrap();
            let expected = expected_nav(page, total_pages, |p| {
                format!("/index_pages/whatsnew_2023_{p}.html")
            });
            let found = navs(&html);
            assert!(
                !found.is_empty(),
                "no pager in whatsnew/year for {page}/{total_pages}"
            );
            for nav in found {
                assert_eq!(nav, expected, "year {page}/{total_pages}");
            }
        }
    }

    #[test]
    fn whatsnew_index_context_matches_contract() {
        let fixture_path = format!(
            "{}/tests/fixtures/whatsnew_data.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let data: WhatsnewData =
            serde_json::from_str(&std::fs::read_to_string(&fixture_path).unwrap()).unwrap();

        let today = NaiveDate::from_ymd_opt(2024, 6, 15).unwrap();
        let ctx = build_whatsnew_index_context(&data, &today, &[2023, 2024]).unwrap();

        let contract_source = include_str!("../../../../../contracts/whatsnew/index.ntzc");
        let contract = natsuzora_contract::parse(contract_source).unwrap();
        natsuzora_contract::validate(&contract, &ctx).unwrap();
    }
}

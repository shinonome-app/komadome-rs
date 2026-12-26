use anyhow::Result;
use serde::Serialize;
use serde_json::Value;

use crate::data::models::NewsData;
use crate::generator::site_paths::{self, SORAMOYOU_FIRST_YEAR};

/// The data of a soramoyou page (`contracts/soramoyou/{index,year}.ntzc`).
#[derive(Serialize)]
struct SoramoyouContext {
    page_title: &'static str,
    bgcolor: &'static str,
    entries: Vec<Entry>,
    year_links: Vec<YearLink>,
}

#[derive(Serialize)]
struct Entry {
    id: i64,
    anchor: String,
    title: String,
    published_on_display: String,
    body_html: String,
}

#[derive(Serialize)]
struct YearLink {
    year: i32,
}

/// Build soramoyou index page context (current year)
pub fn build_soramoyou_index_context(data: &NewsData, current_year: i32) -> Result<Value> {
    page_context(data, current_year)
}

/// Build soramoyou year page context (past year)
pub fn build_soramoyou_year_context(data: &NewsData) -> Result<Value> {
    page_context(data, data.year)
}

/// Both pages link the years from the first one up to (not including) `until_year`: also the
/// years before `SORAMOYOU_FIRST_GENERATED_YEAR`, whose pages are static files.
fn page_context(data: &NewsData, until_year: i32) -> Result<Value> {
    let ctx = SoramoyouContext {
        page_title: "そらもよう | 青空文庫",
        bgcolor: crate::tailwind::bgcolor::WHITE,
        entries: build_entries(&data.entries),
        year_links: (SORAMOYOU_FIRST_YEAR..until_year)
            .map(|year| YearLink { year })
            .collect(),
    };
    Ok(serde_json::to_value(ctx)?)
}

fn build_entries(entries: &[crate::data::models::NewsEntry]) -> Vec<Entry> {
    entries
        .iter()
        .map(|e| {
            let published_on_display = e
                .published_on
                .as_ref()
                .and_then(|s| crate::dates::parse(s).ok())
                .map(|d| {
                    format!(
                        "{}年{:02}月{:02}日",
                        d.year(),
                        crate::dates::month_number(d),
                        d.day()
                    )
                })
                .unwrap_or_default();

            let body_html = super::text::nl2br(&e.body);

            let anchor = site_paths::news_anchor(e.id);

            Entry {
                id: e.id,
                anchor,
                title: e.title.clone(),
                published_on_display,
                body_html,
            }
        })
        .collect()
}

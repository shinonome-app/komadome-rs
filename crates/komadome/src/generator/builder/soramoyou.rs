use anyhow::Result;
use chrono::NaiveDate;
use serde::Serialize;
use serde_json::Value;

use crate::data::models::NewsData;

const BEGIN_YEAR: i32 = 1997;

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

/// Both pages link the years from the first one up to (not including) `until_year`.
fn page_context(data: &NewsData, until_year: i32) -> Result<Value> {
    let ctx = SoramoyouContext {
        page_title: "そらもよう | 青空文庫",
        bgcolor: crate::tailwind::bgcolor::WHITE,
        entries: build_entries(&data.entries),
        year_links: (BEGIN_YEAR..until_year)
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
                .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
                .map(|d| format!("{}年{:02}月{:02}日", d.year(), d.month(), d.day()))
                .unwrap_or_default();

            let body_html = super::nl2br(&e.body);

            let anchor = super::news_anchor(e.id);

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

use chrono::Datelike;

/// Generate soramoyou index page filename
pub fn soramoyou_index_filename() -> String {
    "soramoyouindex.html".to_string()
}

/// Generate soramoyou year page filename
pub fn soramoyou_year_filename(year: i32) -> String {
    format!("soramoyou{year}.html")
}

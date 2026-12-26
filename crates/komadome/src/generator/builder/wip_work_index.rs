use anyhow::Result;
use serde::Serialize;
use serde_json::Value;

use super::WipWorkDetailsView;
use super::pagination::{PageNav, entry_row_number};
use crate::data::models::WipWorkIndexData;
use crate::generator::kana::Kana;

/// The data of a 作業中 作品一覧 page (`contracts/indexes/wip_works.ntzc`).
#[derive(Serialize)]
struct WipWorkIndexContext<'a> {
    page_title: String,
    bgcolor: &'static str,
    kana_symbol: &'a str,
    kana_display: &'a str,
    #[serde(flatten)]
    nav: PageNav,
    works: Vec<Work<'a>>,
}

#[derive(Serialize)]
struct Work<'a> {
    row_number: usize,
    id: i64,
    title: &'a str,
    subtitle: &'a str,
    kana_type_name: &'a str,
    author_text: &'a str,
    base_author_text: &'a str,
    #[serde(flatten)]
    details: WipWorkDetailsView<'a>,
}

pub fn build_wip_work_index_context(data: &WipWorkIndexData) -> Result<Value> {
    let kana = Kana::from_symbol(&data.kana_symbol);
    let display_char = kana.and_then(|k| k.display_char()).unwrap_or("");
    let pg = &data.pagination;

    let works = data
        .works
        .iter()
        .enumerate()
        .map(|(idx, w)| Work {
            row_number: entry_row_number(pg, idx),
            id: w.id,
            title: &w.title,
            subtitle: w.subtitle.as_deref().unwrap_or(""),
            kana_type_name: w.kana_type_name.as_deref().unwrap_or(""),
            author_text: w.author_text.as_deref().unwrap_or(""),
            base_author_text: w.base_author_text.as_deref().unwrap_or(""),
            details: (&w.details).into(),
        })
        .collect();

    Ok(serde_json::to_value(WipWorkIndexContext {
        page_title: format!("作業中　作品一覧：{} | 青空文庫", display_char),
        bgcolor: crate::tailwind::bgcolor::DEFAULT,
        kana_symbol: &data.kana_symbol,
        kana_display: display_char,
        nav: PageNav::from(pg),
        works,
    })?)
}

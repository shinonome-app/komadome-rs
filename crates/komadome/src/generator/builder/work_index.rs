use anyhow::Result;
use serde::Serialize;
use serde_json::Value;

use super::pagination::{PageNav, entry_row_number};
use crate::data::models::WorkIndexData;
use crate::generator::kana::Kana;
use crate::generator::site_paths;

/// The data of a 公開中 作品一覧 page (`contracts/indexes/works.ntzc`).
#[derive(Serialize)]
struct WorkIndexContext<'a> {
    page_title: String,
    bgcolor: &'static str,
    kana_symbol: &'a str,
    display_char: &'a str,
    #[serde(flatten)]
    nav: PageNav,
    works: Vec<Work<'a>>,
}

#[derive(Serialize)]
struct Work<'a> {
    id: i64,
    title: &'a str,
    title_kana: &'a str,
    subtitle: &'a str,
    author_name: &'a str,
    person_id: Option<i64>,
    has_person_id: bool,
    card_path: String,
    row_number: usize,
    kana_type: &'a str,
    author_text: &'a str,
    base_author_text: &'a str,
    translator_text: &'a str,
}

/// Build work index page context
pub fn build_work_index_context(data: &WorkIndexData) -> Result<Value> {
    let kana = Kana::from_symbol(&data.kana_symbol);
    let display_char = kana.and_then(|k| k.display_char()).unwrap_or("");
    let pg = &data.pagination;

    let works = data
        .works
        .iter()
        .enumerate()
        .map(|(i, w)| {
            Ok(Work {
                id: w.id,
                title: &w.title,
                title_kana: w.title_kana.as_deref().unwrap_or(""),
                subtitle: w.subtitle.as_deref().unwrap_or(""),
                author_name: w.author_name.as_deref().unwrap_or(""),
                person_id: w.person_id,
                has_person_id: w.person_id.is_some(),
                card_path: site_paths::card_url(w.id, w.card_person_id.or(w.person_id))?,
                row_number: entry_row_number(pg, i),
                kana_type: w.kana_type.as_deref().unwrap_or(""),
                author_text: w.author_text.as_deref().unwrap_or(""),
                base_author_text: w.base_author_text.as_deref().unwrap_or(""),
                translator_text: w.translator_text.as_deref().unwrap_or(""),
            })
        })
        .collect::<Result<Vec<_>>>()?;

    Ok(serde_json::to_value(WorkIndexContext {
        page_title: format!("公開中　作品一覧：{} | 青空文庫", display_char),
        bgcolor: crate::tailwind::bgcolor::DEFAULT,
        kana_symbol: &data.kana_symbol,
        display_char,
        nav: PageNav::from(pg),
        works,
    })?)
}

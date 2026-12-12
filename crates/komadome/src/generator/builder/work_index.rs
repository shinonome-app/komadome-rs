use anyhow::Result;
use serde::Serialize;
use serde_json::Value;

use super::pagination::{PAGE_SIZE, PageLink, build_pagination};
use crate::data::models::WorkIndexData;
use crate::generator::kana::Kana;

/// The data of a 公開中 作品一覧 page (`contracts/indexes/works.ntzc`).
#[derive(Serialize)]
struct WorkIndexContext<'a> {
    page_title: String,
    bgcolor: &'static str,
    kana_symbol: &'a str,
    display_char: &'a str,
    page: usize,
    total_pages: usize,
    has_prev: bool,
    has_next: bool,
    prev_page: Option<usize>,
    next_page: Option<usize>,
    works: Vec<Work<'a>>,
    pagination: Vec<PageLink>,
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
    let page_offset = (pg.page - 1) * PAGE_SIZE;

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
                card_path: format!(
                    "/cards/{}/card{}.html",
                    super::card_dir(w.id, w.card_person_id.or(w.person_id))?,
                    w.id
                ),
                row_number: page_offset + i + 1,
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
        page: pg.page,
        total_pages: pg.total_pages,
        has_prev: pg.has_prev(),
        has_next: pg.has_next(),
        prev_page: super::prev_page(pg.page),
        next_page: super::next_page(pg.page, pg.total_pages),
        works,
        // Pagination info for building URLs
        pagination: build_pagination(pg.page, pg.total_pages),
    })?)
}

/// Generate the output filename for a work index page
pub fn work_index_filename(kana_symbol: &str, page: usize) -> String {
    format!("sakuhin_{kana_symbol}{page}.html")
}

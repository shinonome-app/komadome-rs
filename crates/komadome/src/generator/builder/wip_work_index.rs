use anyhow::Result;
use serde::Serialize;
use serde_json::Value;

use super::pagination::{PAGE_SIZE, PageLink, build_pagination};
use crate::data::models::WipWorkIndexData;
use crate::generator::kana::Kana;

/// The data of a 作業中 作品一覧 page (`contracts/indexes/wip_works.ntzc`).
#[derive(Serialize)]
struct WipWorkIndexContext<'a> {
    page_title: String,
    bgcolor: &'static str,
    kana_symbol: &'a str,
    kana_display: &'a str,
    page: usize,
    total_pages: usize,
    has_pagination: bool,
    prev_page: Option<usize>,
    next_page: Option<usize>,
    works: Vec<Work<'a>>,
    pagination: Vec<PageLink>,
}

#[derive(Serialize)]
struct Work<'a> {
    row_number: usize,
    id: i64,
    title: &'a str,
    subtitle: &'a str,
    kana_type_name: &'a str,
    author_name: &'a str,
    author_id: String,
    base_author_name: &'a str,
    translator_text: &'a str,
    inputer_text: &'a str,
    proofreader_text: &'a str,
    work_status_name: &'a str,
    started_on: &'a str,
    teihon_title: &'a str,
    teihon_publisher: &'a str,
    teihon_input_edition: &'a str,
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
            row_number: idx + 1 + ((pg.page - 1) * PAGE_SIZE),
            id: w.id,
            title: &w.title,
            subtitle: w.subtitle.as_deref().unwrap_or(""),
            kana_type_name: w.kana_type_name.as_deref().unwrap_or(""),
            author_name: w.author_name.as_deref().unwrap_or(""),
            // 著者未割当の WIP 作品は author_id が null になりうる。契約は scalar(非null) を
            // 要求するので、他フィールドと同様に空文字へデフォルト化する（表示は「()」）。
            author_id: w.author_id.map(|id| id.to_string()).unwrap_or_default(),
            base_author_name: w.base_author_name.as_deref().unwrap_or(""),
            translator_text: w.translator_text.as_deref().unwrap_or(""),
            inputer_text: w.inputer_text.as_deref().unwrap_or(""),
            proofreader_text: w.proofreader_text.as_deref().unwrap_or(""),
            work_status_name: w.work_status_name.as_deref().unwrap_or(""),
            started_on: w.started_on.as_deref().unwrap_or(""),
            teihon_title: w.teihon_title.as_deref().unwrap_or(""),
            teihon_publisher: w.teihon_publisher.as_deref().unwrap_or(""),
            teihon_input_edition: w.teihon_input_edition.as_deref().unwrap_or(""),
        })
        .collect();

    Ok(serde_json::to_value(WipWorkIndexContext {
        page_title: format!("作業中　作品一覧：{} | 青空文庫", display_char),
        bgcolor: crate::tailwind::bgcolor::DEFAULT,
        kana_symbol: &data.kana_symbol,
        kana_display: display_char,
        page: pg.page,
        total_pages: pg.total_pages,
        has_pagination: pg.has_pagination(),
        prev_page: super::prev_page(pg.page),
        next_page: super::next_page(pg.page, pg.total_pages),
        works,
        pagination: build_pagination(pg.page, pg.total_pages),
    })?)
}

pub fn wip_work_index_filename(kana_symbol: &str, page: usize) -> String {
    format!("sakuhin_inp_{kana_symbol}{page}.html")
}

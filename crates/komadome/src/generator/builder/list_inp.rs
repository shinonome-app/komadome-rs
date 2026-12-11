use anyhow::Result;
use serde::Serialize;
use serde_json::Value;

use super::pagination::{PAGE_SIZE, PageLink, build_pagination};
use crate::data::models::ListInpData;

/// The data of a 作業中 作家別作品一覧 page (`contracts/indexes/list_inp.ntzc`).
#[derive(Serialize)]
struct ListInpContext<'a> {
    page_title: String,
    bgcolor: &'static str,
    person_id: i64,
    person_name: &'a str,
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
    translator_text: &'a str,
    inputer_text: &'a str,
    proofreader_text: &'a str,
    work_status_name: &'a str,
    started_on: &'a str,
    teihon_title: &'a str,
    teihon_publisher: &'a str,
    teihon_input_edition: &'a str,
}

pub fn build_list_inp_context(data: &ListInpData) -> Result<Value> {
    let works = data
        .works
        .iter()
        .enumerate()
        .map(|(idx, w)| Work {
            row_number: idx + 1 + ((data.pagination.page - 1) * PAGE_SIZE),
            id: w.id,
            title: &w.title,
            subtitle: w.subtitle.as_deref().unwrap_or(""),
            kana_type_name: w.kana_type_name.as_deref().unwrap_or(""),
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
    let pg = &data.pagination;
    Ok(serde_json::to_value(ListInpContext {
        page_title: format!("作業中　作家別作品一覧：{} | 青空文庫", data.person_name),
        bgcolor: crate::tailwind::bgcolor::DEFAULT,
        person_id: data.person_id,
        person_name: &data.person_name,
        page: pg.page,
        total_pages: pg.total_pages,
        has_pagination: pg.has_pagination(),
        prev_page: super::prev_page(pg.page),
        next_page: super::next_page(pg.page, pg.total_pages),
        works,
        pagination: build_pagination(pg.page, pg.total_pages),
    })?)
}

pub fn list_inp_filename(person_id: i64, page: usize) -> String {
    format!("list_inp{person_id}_{page}.html")
}

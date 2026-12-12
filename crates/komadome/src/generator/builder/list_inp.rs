use anyhow::Result;
use serde::Serialize;
use serde_json::Value;

use super::WipWorkDetailsView;
use super::pagination::{PageNav, entry_row_number};
use crate::data::models::ListInpData;

/// The data of a 作業中 作家別作品一覧 page (`contracts/indexes/list_inp.ntzc`).
#[derive(Serialize)]
struct ListInpContext<'a> {
    page_title: String,
    bgcolor: &'static str,
    person_id: i64,
    person_name: &'a str,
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
    #[serde(flatten)]
    details: WipWorkDetailsView<'a>,
}

pub fn build_list_inp_context(data: &ListInpData) -> Result<Value> {
    let works = data
        .works
        .iter()
        .enumerate()
        .map(|(idx, w)| Work {
            row_number: entry_row_number(&data.pagination, idx),
            id: w.id,
            title: &w.title,
            subtitle: w.subtitle.as_deref().unwrap_or(""),
            kana_type_name: w.kana_type_name.as_deref().unwrap_or(""),
            details: (&w.details).into(),
        })
        .collect();
    let pg = &data.pagination;
    Ok(serde_json::to_value(ListInpContext {
        page_title: format!("作業中　作家別作品一覧：{} | 青空文庫", data.person_name),
        bgcolor: crate::tailwind::bgcolor::DEFAULT,
        person_id: data.person_id,
        person_name: &data.person_name,
        nav: PageNav::from(pg),
        works,
    })?)
}

use anyhow::Result;
use serde::Serialize;
use serde_json::Value;

/// The data of the two static index pages (`contracts/indexes/{top,all}.ntzc`).
#[derive(Serialize)]
struct StaticPageContext {
    page_title: &'static str,
    bgcolor: &'static str,
}

fn context(page_title: &'static str) -> Result<Value> {
    Ok(serde_json::to_value(StaticPageContext {
        page_title,
        bgcolor: crate::tailwind::bgcolor::DEFAULT,
    })?)
}

/// Build context for the index_top page (総合インデックス)
pub fn build_index_top_context() -> Result<Value> {
    context("総合インデックス | 青空文庫")
}

/// Build context for the index_all page (登録全作家インデックス)
pub fn build_index_all_context() -> Result<Value> {
    context("登録全作家インデックス | 青空文庫")
}

use anyhow::Result;
use sqlx::PgPool;
use std::io::Write;
use std::path::Path;

use crate::data::models::{Pagination, WipWorkDetails, WipWorkIndexData, WipWorkIndexItem};
use crate::generator::kana::ROMA2KANA;

use super::db_helpers::KANA_PATTERN;
use super::export_helpers::{PAGE_SIZE, calculate_total_pages, write_jsonl_line};

struct WipWorkRow {
    id: i64,
    title: String,
    subtitle: Option<String>,
    kana_type_name: Option<String>,
    author_name: Option<String>,
    author_id: Option<i64>,
    base_author_name: Option<String>,
    translator_text: Option<String>,
    inputer_text: Option<String>,
    proofreader_text: Option<String>,
    work_status_name: Option<String>,
    started_on: Option<chrono::NaiveDate>,
    teihon_title: Option<String>,
    teihon_publisher: Option<String>,
    teihon_input_edition: Option<String>,
}

pub async fn export(pool: &PgPool, output_dir: &Path) -> Result<usize> {
    println!("Exporting wip_work_indexes.jsonl...");

    let today = crate::clock::build_date();

    let mut file = std::io::BufWriter::new(std::fs::File::create(
        output_dir.join("wip_work_indexes.jsonl"),
    )?);
    let mut count = 0;

    for (symbol, kana_char) in ROMA2KANA {
        let works = fetch_wip_works(pool, *kana_char, today).await?;
        let total_pages = calculate_total_pages(works.len());

        for page in 1..=total_pages {
            let start_idx = (page - 1) * PAGE_SIZE;
            let page_works: Vec<WipWorkIndexItem> = works
                .iter()
                .skip(start_idx)
                .take(PAGE_SIZE)
                .map(|w| WipWorkIndexItem {
                    id: w.id,
                    title: w.title.clone(),
                    subtitle: w.subtitle.clone(),
                    kana_type_name: w.kana_type_name.clone(),
                    author_name: w.author_name.clone(),
                    author_id: w.author_id,
                    base_author_name: w.base_author_name.clone(),
                    details: WipWorkDetails {
                        translator_text: w.translator_text.clone(),
                        inputer_text: w.inputer_text.clone(),
                        proofreader_text: w.proofreader_text.clone(),
                        work_status_name: w.work_status_name.clone(),
                        started_on: w.started_on.map(|d| d.to_string()),
                        teihon_title: w.teihon_title.clone(),
                        teihon_publisher: w.teihon_publisher.clone(),
                        teihon_input_edition: w.teihon_input_edition.clone(),
                    },
                })
                .collect();

            let data = WipWorkIndexData {
                kana_symbol: symbol.to_string(),
                pagination: Pagination { page, total_pages },
                works: page_works,
            };

            write_jsonl_line(&mut file, &data)?;
            count += 1;
        }
    }

    file.flush()?;
    println!("  -> {count} index pages");
    Ok(count)
}

async fn fetch_wip_works(
    pool: &PgPool,
    kana_char: Option<&str>,
    today: chrono::NaiveDate,
) -> Result<Vec<WipWorkRow>> {
    // 通常のカナ列は sortkey 先頭一致 (~)、"zz" 列はカナ以外 (!~) を集める。
    let (pattern, matches) = match kana_char {
        Some(kana) => (format!("^{kana}"), true),
        None => (KANA_PATTERN.to_string(), false),
    };
    let works = sqlx::query_file_as!(
        WipWorkRow,
        "queries/export/wip_work_indexes.sql",
        today,
        pattern,
        matches
    )
    .fetch_all(pool)
    .await?;

    Ok(works)
}

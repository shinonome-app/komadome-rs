use anyhow::Result;
use sqlx::PgPool;
use std::io::Write;
use std::path::Path;

use crate::data::models::{Pagination, WorkIndexData, WorkIndexItem};
use crate::generator::kana::ROMA2KANA;

use super::db_helpers::KANA_PATTERN;
use super::export_helpers::{PAGE_SIZE, calculate_total_pages, write_jsonl_line};

struct WorkRow {
    id: i64,
    title: String,
    title_kana: Option<String>,
    subtitle: Option<String>,
    author_name: Option<String>,
    person_id: Option<i64>,
    card_person_id: Option<i64>,
    kana_type: Option<String>,
    author_text: Option<String>,
    base_author_text: String,
    translator_text: String,
}

pub async fn export(pool: &PgPool, output_dir: &Path) -> Result<usize> {
    println!("Exporting work_indexes.jsonl...");

    let today = crate::clock::build_date();

    let mut file = std::io::BufWriter::new(std::fs::File::create(
        output_dir.join("work_indexes.jsonl"),
    )?);
    let mut count = 0;

    for (symbol, kana_char) in ROMA2KANA {
        let works = fetch_works(pool, *kana_char, today).await?;
        let total_pages = calculate_total_pages(works.len());

        for page in 1..=total_pages {
            let start_idx = (page - 1) * PAGE_SIZE;
            let page_works: Vec<WorkIndexItem> = works
                .iter()
                .skip(start_idx)
                .take(PAGE_SIZE)
                .map(|w| WorkIndexItem {
                    id: w.id,
                    title: w.title.clone(),
                    title_kana: w.title_kana.clone(),
                    subtitle: w.subtitle.clone(),
                    author_name: w.author_name.clone(),
                    person_id: w.person_id,
                    card_person_id: w.card_person_id,
                    kana_type: w.kana_type.clone(),
                    author_text: w.author_text.clone(),
                    base_author_text: Some(w.base_author_text.clone()),
                    translator_text: Some(w.translator_text.clone()),
                })
                .collect();

            let data = WorkIndexData {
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

async fn fetch_works(
    pool: &PgPool,
    kana_char: Option<&str>,
    today: chrono::NaiveDate,
) -> Result<Vec<WorkRow>> {
    // 通常のカナ列は sortkey がその文字で始まるものに一致、
    // "zz" 列はカナ以外 (KANA_PATTERN に一致しない) を集める。
    let (pattern, matches) = match kana_char {
        Some(kana) => (format!("^{kana}"), true),
        None => (KANA_PATTERN.to_string(), false),
    };
    let works = sqlx::query_file_as!(
        WorkRow,
        "queries/export/work_indexes.sql",
        today,
        pattern,
        matches
    )
    .fetch_all(pool)
    .await?;

    Ok(works)
}

use anyhow::Result;
use sqlx::PgPool;
use std::io::Write;
use std::path::Path;

use super::db_helpers::KANA_PATTERN;
use super::export_helpers::{column_display, column_kana_chars, write_jsonl_line};
use crate::data::models::{PersonAllIndexData, PersonAllItem, PersonAllSection};
use crate::generator::kana::COLUMN_CHARS;

#[derive(sqlx::FromRow)]
struct PersonRow {
    id: i64,
    name: String,
    published_count: i64,
    unpublished_count: i64,
    total_count: i64,
    copyright_flag: bool,
}

pub async fn export(pool: &PgPool, output_dir: &Path) -> Result<usize> {
    println!("Exporting person_all_indexes.jsonl...");

    let today = crate::clock::build_date();

    let mut file = std::io::BufWriter::new(std::fs::File::create(
        output_dir.join("person_all_indexes.jsonl"),
    )?);
    let mut count = 0;

    for (column_key, kana_chars) in COLUMN_CHARS {
        let chars = column_kana_chars(kana_chars);
        let mut sections = Vec::new();

        for (idx, kana_char) in chars.iter().enumerate() {
            let people = fetch_all_people(pool, kana_chars, kana_char, today).await?;
            let items: Vec<PersonAllItem> = people
                .into_iter()
                .map(|p| PersonAllItem {
                    id: p.id,
                    name: p.name,
                    published_count: p.published_count,
                    unpublished_count: p.unpublished_count,
                    total_count: p.total_count,
                    copyright_flag: p.copyright_flag,
                })
                .collect();

            sections.push(PersonAllSection {
                kana_char: kana_char.clone(),
                section_index: idx + 1,
                people: items,
            });
        }

        let data = PersonAllIndexData {
            kana_column: column_key.to_string(),
            column_display: column_display(column_key),
            sections,
        };

        write_jsonl_line(&mut file, &data)?;
        count += 1;
    }

    file.flush()?;
    println!("  -> {count} index pages");
    Ok(count)
}

async fn fetch_all_people(
    pool: &PgPool,
    column_chars: &str,
    kana_char: &str,
    today: chrono::NaiveDate,
) -> Result<Vec<PersonRow>> {
    // Use subqueries for counts to match Rails ordering behavior.
    // Rails does Person.where(...) without ORDER BY, which returns results
    // in physical/ctid order. Using a simple SELECT with correlated subqueries
    // preserves this ordering, unlike GROUP BY which uses hash aggregation.
    // "zz" 列はカナ以外 (sortkey が KANA_PATTERN に一致しない = !~)、
    // 通常の列は sortkey が指定文字で始まる (LIKE) ものを集める。
    let (pattern, matches) = if column_chars.is_empty() {
        (KANA_PATTERN.to_string(), false)
    } else {
        (format!("{kana_char}%"), true)
    };
    let people = sqlx::query_file_as!(
        PersonRow,
        "queries/export/person_all_indexes.sql",
        pattern,
        today,
        matches
    )
    .fetch_all(pool)
    .await?;

    Ok(people)
}

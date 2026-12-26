use anyhow::Result;
use sqlx::PgPool;
use std::io::Write;
use std::path::Path;

use super::db_helpers::KANA_PATTERN;
use super::export_helpers::{base_people, column_display, write_jsonl_line};
use crate::data::models::{PersonIndexData, PersonIndexItem, PersonIndexSection};
use crate::generator::kana::COLUMN_CHARS;

struct PersonRow {
    id: i64,
    name: String,
    name_kana: String,
    work_count: i64,
    base_person_ids: Vec<i64>,
    base_person_names: Vec<String>,
    copyright_flag: bool,
}

pub async fn export(pool: &PgPool, output_dir: &Path) -> Result<usize> {
    println!("Exporting person_indexes.jsonl...");

    let today = crate::clock::build_date();

    let mut file = std::io::BufWriter::new(std::fs::File::create(
        output_dir.join("person_indexes.jsonl"),
    )?);
    let mut count = 0;

    for (column_key, kana_chars) in COLUMN_CHARS {
        // "zz"(その他) 列は空表示 (Rails の Kana.new(:zz).to_chars が [] を返すのに対応)。
        let column_display = column_display(column_key);

        let sections = if kana_chars.is_empty() {
            // For "zz" column, create one section with kana_char "他"
            let people = fetch_people(pool, KANA_PATTERN, false, today).await?;
            vec![PersonIndexSection {
                kana_char: "他".to_string(),
                section_index: 1,
                people: people
                    .into_iter()
                    .map(|p| PersonIndexItem {
                        id: p.id,
                        name: p.name,
                        name_kana: p.name_kana,
                        published_works_count: p.work_count as usize,
                        work_count: p.work_count as usize,
                        copyright_flag: p.copyright_flag,
                        base_people: base_people(p.base_person_ids, p.base_person_names),
                    })
                    .collect(),
            }]
        } else {
            // For regular columns, create one section per kana character
            let mut sections = Vec::new();
            for (idx, kana_char) in kana_chars.chars().enumerate() {
                let pattern = format!("{kana_char}%");
                let people = fetch_people(pool, &pattern, true, today).await?;
                sections.push(PersonIndexSection {
                    kana_char: kana_char.to_string(),
                    section_index: idx + 1,
                    people: people
                        .into_iter()
                        .map(|p| PersonIndexItem {
                            id: p.id,
                            name: p.name,
                            name_kana: p.name_kana,
                            published_works_count: p.work_count as usize,
                            work_count: p.work_count as usize,
                            copyright_flag: p.copyright_flag,
                            base_people: base_people(p.base_person_ids, p.base_person_names),
                        })
                        .collect(),
                });
            }
            sections
        };

        let data = PersonIndexData {
            kana_column: column_key.to_string(),
            column_display,
            sections,
        };

        write_jsonl_line(&mut file, &data)?;
        count += 1;
    }

    file.flush()?;
    println!("  -> {count} index pages");
    Ok(count)
}

/// 公開中の人物 (`queries/export/person_indexes.sql`)。`like` が true なら `pattern` は LIKE の式、
/// false なら (かな以外の列) 正規表現で、一致しないものを集める。
async fn fetch_people(
    pool: &PgPool,
    pattern: &str,
    like: bool,
    today: time::Date,
) -> Result<Vec<PersonRow>> {
    Ok(sqlx::query_file_as!(
        PersonRow,
        "queries/export/person_indexes.sql",
        pattern,
        today,
        like
    )
    .fetch_all(pool)
    .await?)
}

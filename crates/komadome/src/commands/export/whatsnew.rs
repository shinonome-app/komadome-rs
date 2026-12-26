use anyhow::Result;
use serde::Serialize;
use sqlx::PgPool;
use std::collections::HashMap;
use std::io::Write;
use std::path::Path;

use super::db_helpers;
use super::export_helpers::{PAGE_SIZE, calculate_total_pages};
use crate::data::models::WhatsnewEntry;

use crate::commands::WHATSNEW_FIRST_YEAR as FIRST_YEAR;

struct WorkRow {
    id: i64,
    title: String,
    subtitle: Option<String>,
    started_on: Option<time::Date>,
}

struct WorkPersonRow {
    work_id: i64,
    role_id: i64,
    person_name: String,
}

struct WorkWorkerRow {
    work_id: i64,
    worker_role_id: i64,
    worker_name: Option<String>,
}

pub async fn export(pool: &PgPool, output_dir: &Path) -> Result<usize> {
    println!("Exporting whatsnew.jsonl...");

    let today = crate::clock::build_date();
    let current_year = today.year();

    let mut file =
        std::io::BufWriter::new(std::fs::File::create(output_dir.join("whatsnew.jsonl"))?);
    let mut count = 0;

    // Current year (year=null in JSON)
    let entries = build_year_entries(pool, current_year, today).await?;
    count += write_paginated(&mut file, &entries, None)?;

    // Past years
    for year in FIRST_YEAR..(current_year) {
        let entries = build_year_entries(pool, year, today).await?;
        count += write_paginated(&mut file, &entries, Some(year))?;
    }

    file.flush()?;
    println!("  -> {count} whatsnew pages");
    Ok(count)
}

async fn build_year_entries(
    pool: &PgPool,
    year: i32,
    until_date: time::Date,
) -> Result<Vec<WhatsnewEntry>> {
    // Fetch works for this year
    let works: Vec<WorkRow> = sqlx::query_file_as!(
        WorkRow,
        "queries/export/whatsnew_works.sql",
        year,
        until_date
    )
    .fetch_all(pool)
    .await?;

    if works.is_empty() {
        return Ok(vec![]);
    }

    let work_ids: Vec<i64> = works.iter().map(|w| w.id).collect();

    // Fetch work_people (authors role_id=1; everyone else goes to the 翻訳者名等 column)
    let work_people: Vec<WorkPersonRow> = sqlx::query_file_as!(
        WorkPersonRow,
        "queries/export/whatsnew_work_people.sql",
        &work_ids
    )
    .fetch_all(pool)
    .await?;

    // Fetch first author person_id for card path
    let card_person_ids: HashMap<i64, i64> = {
        sqlx::query_file!("queries/export/whatsnew_card_people.sql", &work_ids)
            .fetch_all(pool)
            .await?
            .into_iter()
            .map(|r| (r.work_id, r.person_id))
            .collect()
    };

    // Fetch work_workers (inputers worker_role_id=1, proofreaders worker_role_id=2)
    let work_workers: Vec<WorkWorkerRow> = sqlx::query_file_as!(
        WorkWorkerRow,
        "queries/export/whatsnew_work_workers.sql",
        &work_ids
    )
    .fetch_all(pool)
    .await?;

    let people_by_work = db_helpers::group_by(&work_people, |wp| wp.work_id);
    let workers_by_work = db_helpers::group_by(&work_workers, |ww| ww.work_id);

    let entries = works
        .iter()
        .map(|work| {
            let empty_people = vec![];
            let people = people_by_work.get(&work.id).unwrap_or(&empty_people);

            // One name on a line: the page shows each on a line of its own.
            let author_text = join_names(people.iter().filter(|p| p.role_id == 1), "\n");
            let translator_text = join_names(people.iter().filter(|p| p.role_id != 1), "\n");

            let empty_workers = vec![];
            let workers = workers_by_work.get(&work.id).unwrap_or(&empty_workers);

            let inputer_text =
                join_worker_names(workers.iter().filter(|w| w.worker_role_id == 1), "\n");
            let proofreader_text =
                join_worker_names(workers.iter().filter(|w| w.worker_role_id == 2), "\n");

            WhatsnewEntry {
                work_id: work.id,
                title: work.title.clone(),
                subtitle: work.subtitle.clone(),
                card_person_id: card_person_ids.get(&work.id).copied(),
                author_text: non_empty(author_text),
                inputer_text: non_empty(inputer_text),
                proofreader_text: non_empty(proofreader_text),
                translator_text: non_empty(translator_text),
                started_on: work.started_on.map(|d| d.to_string()),
            }
        })
        .collect();

    Ok(entries)
}

fn join_names<'a>(people: impl Iterator<Item = &'a &'a WorkPersonRow>, sep: &str) -> String {
    people
        .map(|p| p.person_name.as_str())
        .collect::<Vec<_>>()
        .join(sep)
}

fn join_worker_names<'a>(
    workers: impl Iterator<Item = &'a &'a WorkWorkerRow>,
    sep: &str,
) -> String {
    workers
        .filter_map(|w| w.worker_name.as_deref())
        .collect::<Vec<_>>()
        .join(sep)
}

fn non_empty(s: String) -> Option<String> {
    if s.is_empty() { None } else { Some(s) }
}

fn write_paginated(
    file: &mut std::io::BufWriter<std::fs::File>,
    entries: &[WhatsnewEntry],
    year: Option<i32>,
) -> Result<usize> {
    // Ruby (komadome) は対象年に published 作品が無ければページ自体を生成しないので、
    // entries が空のとき write_paginated は何も書かない (現年・過去年とも同じ扱い)。
    if entries.is_empty() {
        return Ok(0);
    }

    // entries が空のケースは上で早期 return 済みなので calculate_total_pages の
    // 「0 件でも 1 ページ」挙動には到達しない (= 従来の ceil と同値)。
    let total_pages = calculate_total_pages(entries.len());

    let mut count = 0;

    for page in 1..=total_pages {
        let start_idx = (page - 1) * PAGE_SIZE;
        let page_entries: Vec<&WhatsnewEntry> =
            entries.iter().skip(start_idx).take(PAGE_SIZE).collect();

        let data = WhatsnewPageData {
            year,
            page,
            total_pages,
            entries: &page_entries,
        };

        serde_json::to_writer(&mut *file, &data)?;
        file.write_all(b"\n")?;
        count += 1;
    }

    Ok(count)
}

/// Export-specific paginated wrapper (uses borrowed references)
#[derive(Serialize)]
struct WhatsnewPageData<'a> {
    year: Option<i32>,
    page: usize,
    total_pages: usize,
    entries: &'a Vec<&'a WhatsnewEntry>,
}

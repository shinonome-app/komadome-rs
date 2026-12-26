use anyhow::Result;
use sqlx::PgPool;
use std::io::Write;
use std::path::Path;

use crate::data::models::{ListInpData, ListInpWorkItem, Pagination, WipWorkDetails};

use super::db_helpers::group_by;
use super::export_helpers::{PAGE_SIZE, calculate_total_pages, write_jsonl_line};

struct PersonWithCountRow {
    id: i64,
    name: String,
    #[allow(dead_code)]
    work_count: i64,
}

struct WorkRow {
    person_id: i64,
    id: i64,
    title: String,
    subtitle: Option<String>,
    kana_type_name: Option<String>,
    translator_text: Option<String>,
    inputer_text: Option<String>,
    proofreader_text: Option<String>,
    work_status_name: Option<String>,
    started_on: Option<time::Date>,
    teihon_title: Option<String>,
    teihon_publisher: Option<String>,
    teihon_input_edition: Option<String>,
    // The three below are selected only because SELECT DISTINCT needs the ORDER BY columns.
    #[allow(dead_code)]
    sortkey: Option<String>,
    #[allow(dead_code)]
    title_kana: Option<String>,
    #[allow(dead_code)]
    subtitle_kana: Option<String>,
}

pub async fn export(pool: &PgPool, output_dir: &Path) -> Result<usize> {
    println!("Exporting list_inp.jsonl...");

    let today = crate::clock::build_date();

    // Find all persons who have unpublished works (any role)
    let persons: Vec<PersonWithCountRow> = sqlx::query_file_as!(
        PersonWithCountRow,
        "queries/export/list_inp_persons.sql",
        today
    )
    .fetch_all(pool)
    .await?;

    // Fetch every person's unpublished works in a single batched query (avoids N+1),
    // then group in memory by person_id. Rows are ordered by person_id first so each
    // person's works keep their sortkey order within the grouped Vec.
    let person_ids: Vec<i64> = persons.iter().map(|p| p.id).collect();
    let all_works = fetch_persons_wip_works(pool, &person_ids, today).await?;
    let works_by_person = group_by(&all_works, |w| w.person_id);
    let empty: Vec<&WorkRow> = Vec::new();

    let mut file =
        std::io::BufWriter::new(std::fs::File::create(output_dir.join("list_inp.jsonl"))?);
    let mut count = 0;

    for person in &persons {
        let works = works_by_person.get(&person.id).unwrap_or(&empty);
        let total_pages = calculate_total_pages(works.len());

        for page in 1..=total_pages {
            let start_idx = (page - 1) * PAGE_SIZE;
            let page_works: Vec<ListInpWorkItem> = works
                .iter()
                .skip(start_idx)
                .take(PAGE_SIZE)
                .map(|w| ListInpWorkItem {
                    id: w.id,
                    title: w.title.clone(),
                    subtitle: w.subtitle.clone(),
                    kana_type_name: w.kana_type_name.clone(),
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

            let data = ListInpData {
                person_id: person.id,
                person_name: person.name.clone(),
                pagination: Pagination { page, total_pages },
                works: page_works,
            };

            write_jsonl_line(&mut file, &data)?;
            count += 1;
        }
    }

    file.flush()?;
    println!("  -> {} list pages for {} persons", count, persons.len());
    Ok(count)
}

async fn fetch_persons_wip_works(
    pool: &PgPool,
    person_ids: &[i64],
    today: time::Date,
) -> Result<Vec<WorkRow>> {
    let works = sqlx::query_file_as!(
        WorkRow,
        "queries/export/list_inp_works.sql",
        person_ids,
        today
    )
    .fetch_all(pool)
    .await?;

    Ok(works)
}

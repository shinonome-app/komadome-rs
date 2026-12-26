use anyhow::Result;
use sqlx::PgPool;
use std::io::Write;
use std::path::Path;

use super::db_helpers;
use super::export_helpers::write_jsonl_line;
use crate::data::models::{
    OtherBasePerson, Person, PersonPageData, PersonWorkInfo, SiteInfo, WorkPersonRef,
};

// DB row types
struct PersonRow {
    id: i64,
    last_name: String,
    first_name: Option<String>,
    last_name_kana: String,
    first_name_kana: Option<String>,
    name_en: Option<String>,
    born_on: Option<String>,
    died_on: Option<String>,
    copyright_flag: bool,
    description: Option<String>,
    sortkey: Option<String>,
}

struct PersonWorkRow {
    person_id: i64,
    work_id: i64,
    title: String,
    title_kana: Option<String>,
    subtitle: Option<String>,
    sortkey: Option<String>,
    subtitle_kana: Option<String>,
    role_name: Option<String>,
    role_id: i64,
    kana_type_name: Option<String>,
    card_person_id: Option<i64>,
}

struct WorkPersonRow {
    work_id: i64,
    person_id: i64,
    name: String,
    role_name: Option<String>,
    #[allow(dead_code)]
    role_id: i64,
}

struct PersonSiteRow {
    person_id: i64,
    site_name: Option<String>,
    site_url: Option<String>,
    site_note: Option<String>,
}

struct OtherBasePersonRow {
    person_id: i64,
    original_person_id: i64,
    name: String,
}

pub async fn export(pool: &PgPool, output_dir: &Path) -> Result<usize> {
    println!("Exporting person_pages.jsonl...");

    let today = crate::clock::build_date();

    // Fetch all people
    let people: Vec<PersonRow> =
        sqlx::query_file_as!(PersonRow, "queries/export/person_pages_people.sql")
            .fetch_all(pool)
            .await?;

    let person_ids: Vec<i64> = people.iter().map(|p| p.id).collect();

    // Fetch published and unpublished works for all people
    let work_rows = fetch_works(pool, &person_ids, today, true).await?;
    let unpublished_work_rows = fetch_works(pool, &person_ids, today, false).await?;

    // Fetch all work_people for published and unpublished works (for work_people field)
    let all_work_ids: Vec<i64> = work_rows
        .iter()
        .chain(unpublished_work_rows.iter())
        .map(|wr| wr.work_id)
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();

    let work_people_rows: Vec<WorkPersonRow> = if all_work_ids.is_empty() {
        vec![]
    } else {
        sqlx::query_file_as!(
            WorkPersonRow,
            "queries/export/person_pages_work_people.sql",
            &all_work_ids
        )
        .fetch_all(pool)
        .await?
    };

    // Fetch person sites
    let site_rows: Vec<PersonSiteRow> = sqlx::query_file_as!(
        PersonSiteRow,
        "queries/export/person_pages_sites.sql",
        &person_ids
    )
    .fetch_all(pool)
    .await?;

    // Fetch other_base_people
    let other_base_people_rows: Vec<OtherBasePersonRow> = sqlx::query_file_as!(
        OtherBasePersonRow,
        "queries/export/person_pages_other_base_people.sql",
        &person_ids
    )
    .fetch_all(pool)
    .await?;

    // Group by person_id / work_id
    let works_by_person = db_helpers::group_by(&work_rows, |wr| wr.person_id);
    let unpub_by_person = db_helpers::group_by(&unpublished_work_rows, |wr| wr.person_id);
    let wp_by_work = db_helpers::group_by(&work_people_rows, |wp| wp.work_id);
    let sites_by_person = db_helpers::group_by(&site_rows, |sr| sr.person_id);
    let obp_by_person = db_helpers::group_by(&other_base_people_rows, |r| r.person_id);

    let mut file = std::io::BufWriter::new(std::fs::File::create(
        output_dir.join("person_pages.jsonl"),
    )?);
    let mut count = 0;

    for person in &people {
        let build_works = |rows: Option<&Vec<&PersonWorkRow>>| -> Vec<PersonWorkInfo> {
            let empty = vec![];
            rows.unwrap_or(&empty)
                .iter()
                .map(|wr| {
                    let work_people: Vec<WorkPersonRef> = wp_by_work
                        .get(&wr.work_id)
                        .unwrap_or(&vec![])
                        .iter()
                        .filter(|wp| wp.person_id != person.id)
                        .map(|wp| WorkPersonRef {
                            person_id: wp.person_id,
                            name: wp.name.clone(),
                            role_name: wp.role_name.clone(),
                        })
                        .collect();

                    PersonWorkInfo {
                        id: wr.work_id,
                        title: wr.title.clone(),
                        title_kana: wr.title_kana.clone(),
                        subtitle: wr.subtitle.clone(),
                        sortkey: wr.sortkey.clone(),
                        subtitle_kana: wr.subtitle_kana.clone(),
                        role: wr.role_name.clone(),
                        role_id: wr.role_id,
                        kana_type: wr.kana_type_name.clone(),
                        card_person_id: wr.card_person_id,
                        work_people,
                    }
                })
                .collect()
        };

        let works = build_works(works_by_person.get(&person.id));
        let unpublished_works = build_works(unpub_by_person.get(&person.id));

        let empty_sites = vec![];
        let sites: Vec<SiteInfo> = sites_by_person
            .get(&person.id)
            .unwrap_or(&empty_sites)
            .iter()
            .map(|sr| SiteInfo {
                name: sr.site_name.clone(),
                url: sr.site_url.clone(),
                note: sr.site_note.clone(),
            })
            .collect();

        let empty_obp = vec![];
        let other_base_people: Vec<OtherBasePerson> = obp_by_person
            .get(&person.id)
            .unwrap_or(&empty_obp)
            .iter()
            .map(|r| OtherBasePerson {
                id: r.original_person_id,
                name: r.name.clone(),
            })
            .collect();

        let data = PersonPageData {
            person: Person {
                id: person.id,
                last_name: person.last_name.clone(),
                first_name: person.first_name.clone(),
                last_name_kana: person.last_name_kana.clone(),
                first_name_kana: person.first_name_kana.clone(),
                name_en: person.name_en.clone(),
                born_on: person.born_on.clone(),
                died_on: person.died_on.clone(),
                copyright_flag: person.copyright_flag,
                description: person.description.clone(),
                sortkey: person.sortkey.clone(),
            },
            works,
            unpublished_works,
            sites,
            other_base_people,
        };

        write_jsonl_line(&mut file, &data)?;
        count += 1;
    }

    file.flush()?;
    println!("  -> {count} people");
    Ok(count)
}

/// 作家の作品 (`queries/export/person_works.sql`)。`published` が true なら公開済み、false なら作業中。
async fn fetch_works(
    pool: &PgPool,
    person_ids: &[i64],
    today: time::Date,
    published: bool,
) -> Result<Vec<PersonWorkRow>> {
    Ok(sqlx::query_file_as!(
        PersonWorkRow,
        "queries/export/person_works.sql",
        person_ids,
        today,
        published
    )
    .fetch_all(pool)
    .await?)
}

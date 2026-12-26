use anyhow::Result;
use sqlx::PgPool;
use std::collections::HashMap;
use std::io::Write;
use std::path::Path;

use super::db_helpers;
use super::export_helpers::{cleanup_note, write_jsonl_line};
use crate::data::models::{
    AuthorInfo, BibclassInfo, CardData, OriginalBookInfo, PersonRef, SiteInfo, WorkPersonDetail,
    WorkWorkerInfo, WorkfileInfo,
};
use crate::generator::site_paths;

// DB row types
struct WorkRow {
    id: i64,
    title: String,
    title_kana: Option<String>,
    subtitle: Option<String>,
    subtitle_kana: Option<String>,
    original_title: Option<String>,
    collection: Option<String>,
    collection_kana: Option<String>,
    kana_type_name: Option<String>,
    started_on: Option<time::Date>,
    note: Option<String>,
    first_appearance: Option<String>,
    description: Option<String>,
}

struct WorkPersonRow {
    work_id: i64,
    person_id: i64,
    role_id: i64,
    role_name: String,
    person_name: String,
    person_name_kana: String,
    person_name_en: Option<String>,
    born_on: Option<String>,
    died_on: Option<String>,
    person_description: Option<String>,
    copyright_flag: bool,
}

struct WorkfileRow {
    id: i64,
    work_id: i64,
    filename: Option<String>,
    filesize: Option<i32>,
    filetype_name: Option<String>,
    filetype_id: i64,
    filetype_extension: Option<String>,
    compresstype_extension: Option<String>,
    is_html: bool,
    compresstype_name: Option<String>,
    charset_name: Option<String>,
    file_encoding_name: Option<String>,
    url: Option<String>,
    registered_on: Option<time::Date>,
    last_updated_on: Option<time::Date>,
}

struct OriginalBookRow {
    work_id: i64,
    title: String,
    publisher: Option<String>,
    first_pubdate: Option<String>,
    input_edition: Option<String>,
    proof_edition: Option<String>,
    note: Option<String>,
    booktype_name: Option<String>,
    booktype_id: Option<i64>,
}

struct WorkWorkerRow {
    work_id: i64,
    worker_name: Option<String>,
    worker_role_name: Option<String>,
}

struct BibclassRow {
    work_id: i64,
    name: String,
    num: String,
    note: Option<String>,
}

struct WorkSiteRow {
    work_id: i64,
    site_name: Option<String>,
    site_url: Option<String>,
    site_note: Option<String>,
}

// Row -> DTO conversions. Each関連レコードの「行→DTO」変換を1箇所に閉じ込める。
impl From<&WorkfileRow> for WorkfileInfo {
    fn from(wf: &WorkfileRow) -> Self {
        WorkfileInfo {
            id: wf.id,
            filename: site_paths::workfile_name(
                wf.work_id,
                wf.filename.as_deref(),
                wf.filetype_extension.as_deref(),
                wf.compresstype_extension.as_deref(),
            ),
            filesize: wf.filesize,
            filetype: wf.filetype_name.clone(),
            filetype_id: wf.filetype_id,
            is_html: wf.is_html,
            compresstype: wf.compresstype_name.clone(),
            charset: wf.charset_name.clone(),
            file_encoding: wf.file_encoding_name.clone(),
            url: wf.url.clone(),
            registered_on: wf.registered_on.map(|d| d.to_string()),
            last_updated_on: wf.last_updated_on.map(|d| d.to_string()),
        }
    }
}

impl From<&OriginalBookRow> for OriginalBookInfo {
    fn from(ob: &OriginalBookRow) -> Self {
        OriginalBookInfo {
            title: ob.title.clone(),
            publisher: ob.publisher.clone(),
            first_pubdate: ob.first_pubdate.clone(),
            input_edition: ob.input_edition.clone(),
            proof_edition: ob.proof_edition.clone(),
            note: ob.note.clone(),
            booktype: ob.booktype_name.clone(),
            booktype_id: ob.booktype_id,
        }
    }
}

impl From<&WorkWorkerRow> for WorkWorkerInfo {
    fn from(ww: &WorkWorkerRow) -> Self {
        WorkWorkerInfo {
            name: ww.worker_name.clone(),
            role: ww.worker_role_name.clone(),
        }
    }
}

impl From<&BibclassRow> for BibclassInfo {
    fn from(bc: &BibclassRow) -> Self {
        BibclassInfo {
            name: bc.name.clone(),
            num: bc.num.clone(),
            note: bc.note.clone(),
        }
    }
}

impl From<&WorkSiteRow> for SiteInfo {
    fn from(ws: &WorkSiteRow) -> Self {
        SiteInfo {
            name: ws.site_name.clone(),
            url: ws.site_url.clone(),
            note: ws.site_note.clone(),
        }
    }
}

impl From<&WorkPersonRow> for WorkPersonDetail {
    fn from(wp: &WorkPersonRow) -> Self {
        WorkPersonDetail {
            role_name: wp.role_name.clone(),
            person_id: wp.person_id,
            name: wp.person_name.clone(),
            name_kana: wp.person_name_kana.clone(),
            name_en: wp.person_name_en.clone(),
            born_on: wp.born_on.clone(),
            died_on: wp.died_on.clone(),
            description: wp.person_description.clone(),
            copyright_flag: wp.copyright_flag,
        }
    }
}

/// `group_by` の結果から特定 work_id 分の行を取り出し、DTO へ変換する。
fn collect_infos<R, T>(grouped: &HashMap<i64, Vec<&R>>, work_id: i64) -> Vec<T>
where
    for<'r> T: From<&'r R>,
{
    grouped
        .get(&work_id)
        .map(|rows| rows.iter().map(|&r| T::from(r)).collect())
        .unwrap_or_default()
}

/// 1作品に紐づく関連データ(人物・ファイル・底本など)を組み立て済み DTO として束ねる。
/// person ごとのカード生成では、ここに集約した値を clone して使う。
struct WorkAssociations {
    authors: Vec<AuthorInfo>,
    translators: Vec<PersonRef>,
    editors: Vec<PersonRef>,
    workfiles: Vec<WorkfileInfo>,
    original_books: Vec<OriginalBookInfo>,
    work_workers: Vec<WorkWorkerInfo>,
    bibclasses: Vec<BibclassInfo>,
    sites: Vec<SiteInfo>,
    work_people_details: Vec<WorkPersonDetail>,
    note: Option<String>,
    /// カードを置く人物: 最初の著者 (role 1 のうち人物 ID が最小。docs/sql.md)。著者がいなければ None。
    card_person_id: Option<i64>,
}

impl WorkAssociations {
    fn build(
        work: &WorkRow,
        people: &[&WorkPersonRow],
        files_by_work: &HashMap<i64, Vec<&WorkfileRow>>,
        books_by_work: &HashMap<i64, Vec<&OriginalBookRow>>,
        workers_by_work: &HashMap<i64, Vec<&WorkWorkerRow>>,
        bibclasses_by_work: &HashMap<i64, Vec<&BibclassRow>>,
        sites_by_work: &HashMap<i64, Vec<&WorkSiteRow>>,
    ) -> Self {
        let authors: Vec<AuthorInfo> = people
            .iter()
            .filter(|wp| wp.role_id == 1)
            .map(|wp| AuthorInfo {
                id: wp.person_id,
                name: wp.person_name.clone(),
                name_kana: wp.person_name_kana.clone(),
                copyright_flag: wp.copyright_flag,
            })
            .collect();

        let person_refs = |role_id: i64| -> Vec<PersonRef> {
            people
                .iter()
                .filter(|wp| wp.role_id == role_id)
                .map(|wp| PersonRef {
                    id: wp.person_id,
                    name: wp.person_name.clone(),
                    name_kana: wp.person_name_kana.clone(),
                })
                .collect()
        };

        // The rows come by role and person id (cards_work_people.sql), as Rails has them:
        // work.work_people.order(:role_id, :person_id). So the first of `authors` is the first
        // author: the one with the smallest person id.
        let work_people_details: Vec<WorkPersonDetail> =
            people.iter().map(|wp| (*wp).into()).collect();
        let card_person_id = authors.first().map(|a| a.id);

        WorkAssociations {
            authors,
            translators: person_refs(2),
            editors: person_refs(3),
            workfiles: collect_infos(files_by_work, work.id),
            original_books: collect_infos(books_by_work, work.id),
            work_workers: collect_infos(workers_by_work, work.id),
            bibclasses: collect_infos(bibclasses_by_work, work.id),
            sites: collect_infos(sites_by_work, work.id),
            work_people_details,
            // No note (NULL or empty) is None, and the card has no 備考 row; a note that is only
            // the link.js tag is Some(""), and the row is there (CardData::note).
            note: work
                .note
                .as_deref()
                .filter(|note| !note.is_empty())
                .map(cleanup_note),
            card_person_id,
        }
    }
}

/// 1作品×1人物のカード DTO を組み立てる。
fn build_card(work: &WorkRow, person_id: i64, assoc: &WorkAssociations) -> CardData {
    CardData {
        work_id: work.id,
        person_id,
        title: work.title.clone(),
        title_kana: work.title_kana.clone(),
        subtitle: work.subtitle.clone(),
        subtitle_kana: work.subtitle_kana.clone(),
        original_title: work.original_title.clone(),
        collection: work.collection.clone(),
        collection_kana: work.collection_kana.clone(),
        kana_type: work.kana_type_name.clone(),
        started_on: work.started_on.map(|d| d.to_string()),
        note: assoc.note.clone(),
        first_appearance: work.first_appearance.clone(),
        description: work.description.clone(),
        authors: assoc.authors.clone(),
        translators: assoc.translators.clone(),
        editors: assoc.editors.clone(),
        workfiles: assoc.workfiles.clone(),
        original_books: assoc.original_books.clone(),
        work_workers: assoc.work_workers.clone(),
        bibclasses: assoc.bibclasses.clone(),
        sites: assoc.sites.clone(),
        work_people_details: assoc.work_people_details.clone(),
    }
}

pub async fn export(pool: &PgPool, output_dir: &Path) -> Result<usize> {
    println!("Exporting cards.jsonl...");

    let today = crate::clock::build_date();

    // Fetch published works with kana_type name
    let works: Vec<WorkRow> =
        sqlx::query_file_as!(WorkRow, "queries/export/cards_works.sql", today)
            .fetch_all(pool)
            .await?;

    let work_ids: Vec<i64> = works.iter().map(|w| w.id).collect();

    if work_ids.is_empty() {
        let file = std::fs::File::create(output_dir.join("cards.jsonl"))?;
        drop(file);
        println!("  -> 0 cards");
        return Ok(0);
    }

    // Fetch all related data in bulk
    let work_people: Vec<WorkPersonRow> = sqlx::query_file_as!(
        WorkPersonRow,
        "queries/export/cards_work_people.sql",
        &work_ids
    )
    .fetch_all(pool)
    .await?;

    let workfiles: Vec<WorkfileRow> =
        sqlx::query_file_as!(WorkfileRow, "queries/export/cards_workfiles.sql", &work_ids)
            .fetch_all(pool)
            .await?;

    let original_books: Vec<OriginalBookRow> = sqlx::query_file_as!(
        OriginalBookRow,
        "queries/export/cards_original_books.sql",
        &work_ids
    )
    .fetch_all(pool)
    .await?;

    let work_workers: Vec<WorkWorkerRow> = sqlx::query_file_as!(
        WorkWorkerRow,
        "queries/export/cards_work_workers.sql",
        &work_ids
    )
    .fetch_all(pool)
    .await?;

    let bibclasses: Vec<BibclassRow> = sqlx::query_file_as!(
        BibclassRow,
        "queries/export/cards_bibclasses.sql",
        &work_ids
    )
    .fetch_all(pool)
    .await?;

    let work_sites: Vec<WorkSiteRow> = sqlx::query_file_as!(
        WorkSiteRow,
        "queries/export/cards_work_sites.sql",
        &work_ids
    )
    .fetch_all(pool)
    .await?;

    // Group related data by work_id
    let people_by_work = db_helpers::group_by(&work_people, |wp| wp.work_id);
    let files_by_work = db_helpers::group_by(&workfiles, |wf| wf.work_id);
    let books_by_work = db_helpers::group_by(&original_books, |ob| ob.work_id);
    let workers_by_work = db_helpers::group_by(&work_workers, |ww| ww.work_id);
    let bibclasses_by_work = db_helpers::group_by(&bibclasses, |bc| bc.work_id);
    let sites_by_work = db_helpers::group_by(&work_sites, |ws| ws.work_id);

    // Build cards - one card per work, under its first author
    let mut file = std::io::BufWriter::new(std::fs::File::create(output_dir.join("cards.jsonl"))?);
    let mut count = 0;

    let empty_people: Vec<&WorkPersonRow> = vec![];
    for work in &works {
        let people = people_by_work.get(&work.id).unwrap_or(&empty_people);

        let assoc = WorkAssociations::build(
            work,
            people,
            &files_by_work,
            &books_by_work,
            &workers_by_work,
            &bibclasses_by_work,
            &sites_by_work,
        );

        // One card per work, filed under its first author, as on the published site. A work
        // without an author has no card (the export stops before this for a published one:
        // checks::published_works_have_an_author). The placeholder person 0 ("著者なし") is
        // written like any other; the build leaves its cards out.
        if let Some(person_id) = assoc.card_person_id {
            let card = build_card(work, person_id, &assoc);
            write_jsonl_line(&mut file, &card)?;
            count += 1;
        }
    }

    file.flush()?;
    println!("  -> {count} cards");
    Ok(count)
}

use anyhow::Result;
use sqlx::PgPool;
use std::io::Write;
use std::path::Path;

use crate::data::models::{TopNewWork, TopPageData, TopTopic};

/// 指定年に公開 (work_status_id = 1, started_on <= today) された作品の最新 started_on。
async fn max_started_on(pool: &PgPool, today: time::Date, year: i32) -> Result<Option<time::Date>> {
    let row = sqlx::query_file!("queries/export/top_latest_date.sql", today, year)
        .fetch_one(pool)
        .await?;
    Ok(row.started_on)
}

struct NewWorkRow {
    id: i64,
    title: String,
    subtitle: Option<String>,
    #[allow(dead_code)]
    started_on: Option<time::Date>,
}

struct WorkPersonRow {
    work_id: i64,
    person_id: i64,
    person_name: String,
}

struct NewsRow {
    id: i64,
    title: String,
    published_on: Option<time::Date>,
}

pub async fn export(pool: &PgPool, output_dir: &Path) -> Result<usize> {
    println!("Exporting top.json...");

    let today = crate::clock::build_date();
    let current_year = today.year();

    // Find the latest published date (try current year first, then previous year)
    let latest_date: Option<time::Date> = match max_started_on(pool, today, current_year).await? {
        Some(d) => Some(d),
        None => max_started_on(pool, today, current_year - 1).await?,
    };

    // Fetch new works for that date
    let new_works_rows: Vec<NewWorkRow> = if let Some(date) = latest_date {
        sqlx::query_file_as!(NewWorkRow, "queries/export/top_new_works.sql", date)
            .fetch_all(pool)
            .await?
    } else {
        vec![]
    };

    let work_ids: Vec<i64> = new_works_rows.iter().map(|w| w.id).collect();

    // Fetch authors for new works
    let authors: Vec<WorkPersonRow> = if !work_ids.is_empty() {
        sqlx::query_file_as!(WorkPersonRow, "queries/export/top_authors.sql", &work_ids)
            .fetch_all(pool)
            .await?
    } else {
        vec![]
    };

    let authors_by_work = super::db_helpers::group_by(&authors, |a| a.work_id);

    let new_works: Vec<TopNewWork> = new_works_rows
        .iter()
        .map(|w| {
            let empty = vec![];
            let work_authors = authors_by_work.get(&w.id).unwrap_or(&empty);
            let author_text = work_authors
                .iter()
                .map(|a| a.person_name.as_str())
                .collect::<Vec<_>>()
                .join("、");
            // The first author (docs/sql.md): of the authors, the one with the smallest person id.
            // The names above stay in the order of the rows (the order they were registered).
            let card_person_id = work_authors.iter().map(|a| a.person_id).min();

            TopNewWork {
                work_id: w.id,
                title: w.title.clone(),
                subtitle: w.subtitle.clone(),
                author_text: if author_text.is_empty() {
                    None
                } else {
                    Some(author_text)
                },
                card_person_id,
            }
        })
        .collect();

    // Latest news entry published_on
    let latest_news: Option<NewsRow> =
        sqlx::query_file_as!(NewsRow, "queries/export/top_latest_news.sql", today)
            .fetch_optional(pool)
            .await?;

    // Topics (flagged news entries, latest 10)
    let topic_rows: Vec<NewsRow> =
        sqlx::query_file_as!(NewsRow, "queries/export/top_topics.sql", today)
            .fetch_all(pool)
            .await?;

    let topics: Vec<TopTopic> = topic_rows
        .into_iter()
        .map(|r| TopTopic {
            id: r.id,
            title: r.title,
            year: r.published_on.map(|d| d.year()),
            published_on: r.published_on.map(|d| d.to_string()),
        })
        .collect();

    // Work counts
    let works_count: i64 =
        sqlx::query_file_scalar!("queries/export/top_published_count.sql", today)
            .fetch_one(pool)
            .await?;

    // Copyright count: works where any associated person has copyright_flag = true
    let works_copyright_count: i64 =
        sqlx::query_file_scalar!("queries/export/top_copyright_count.sql", today)
            .fetch_one(pool)
            .await?;

    let works_noncopyright_count = works_count - works_copyright_count;

    // Latest published editable content (natsuzora fragment edited in shinonome admin).
    // Ordering matches shinonome's EditableContent.latest_published_for.
    let editable_content: Option<String> =
        sqlx::query_file_scalar!("queries/export/top_editable_content.sql")
            .fetch_optional(pool)
            .await?
            .flatten()
            .filter(|s: &String| !s.trim().is_empty());

    let data = TopPageData {
        new_works,
        new_works_published_on: latest_date.map(|d| d.to_string()),
        latest_news_published_on: latest_news.and_then(|n| n.published_on.map(|d| d.to_string())),
        topics,
        works_count,
        works_copyright_count,
        works_noncopyright_count,
        editable_content,
    };

    let mut file = std::io::BufWriter::new(std::fs::File::create(output_dir.join("top.json"))?);
    serde_json::to_writer_pretty(&mut file, &data)?;
    file.flush()?;

    println!("  -> top.json");
    Ok(1)
}

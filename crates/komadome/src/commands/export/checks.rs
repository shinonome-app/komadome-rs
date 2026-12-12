//! Checks of the data that run before anything is exported, so that bad data stops the export
//! (with the works named) instead of reaching the build.

use anyhow::{Result, bail};
use chrono::NaiveDate;
use sqlx::PgPool;

/// How many works the error names; the rest are counted.
const NAMED: usize = 20;

/// Every published work must have an author.
///
/// The URL of a work's card is `/cards/<its first author>/card<id>.html`, and the pages that link a
/// card (whatsnew, top, the work and person lists) are built from this data. A published work with
/// no author has no such URL, so exporting it would only move the failure to the build.
pub async fn published_works_have_an_author(pool: &PgPool, today: NaiveDate) -> Result<()> {
    let works = sqlx::query_file!("queries/export/works_without_author.sql", today)
        .fetch_all(pool)
        .await?;
    if works.is_empty() {
        return Ok(());
    }

    let named: Vec<String> = works
        .iter()
        .take(NAMED)
        .map(|w| format!("  {} {}", w.id, w.title))
        .collect();
    let more = works.len().saturating_sub(NAMED);
    bail!(
        "{} published work(s) have no author, so the URL of their cards cannot be built \
         (give each an author, or unpublish it):\n{}{}",
        works.len(),
        named.join("\n"),
        if more > 0 {
            format!("\n  ... and {more} more")
        } else {
            String::new()
        }
    );
}

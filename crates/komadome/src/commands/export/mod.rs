mod cards;
pub(crate) mod checks;
pub mod db;
pub mod db_helpers;
pub mod export_helpers;
mod list_inp;
mod masters;
mod news;
mod person_all_indexes;
mod person_indexes;
mod person_pages;
mod top;
mod whatsnew;
mod wip_person_indexes;
mod wip_work_indexes;
mod work_indexes;

use anyhow::Result;
use clap::ValueEnum;
use sqlx::PgPool;
use std::fs;
use std::path::Path;
use std::time::Instant;

use crate::cli::{ExportArgs, ExportTarget};
use crate::config::Config;

pub async fn run(config: &Config, args: ExportArgs) -> Result<()> {
    let start = Instant::now();

    let pool = db::connect(config).await?;

    let output_dir = &config.data.directory;
    fs::create_dir_all(output_dir)?;

    // Bad data stops here, with the works named, not in the build.
    checks::published_works_have_an_author(&pool, crate::clock::build_date()).await?;

    println!("Exporting to {}...\n", output_dir.display());

    match args.only {
        Some(target) => export_one(target, &pool, output_dir).await?,
        // `None` => 全種別を宣言順にエクスポート。
        None => {
            for &target in ExportTarget::value_variants() {
                export_one(target, &pool, output_dir).await?;
            }
        }
    }

    pool.close().await;

    let elapsed = start.elapsed();
    println!("\nExport complete in {:.2}s", elapsed.as_secs_f64());

    Ok(())
}

/// 1種別をエクスポートする。網羅 match なので `ExportTarget` に追加すると
/// コンパイルエラーで漏れを検知できる。
pub(crate) async fn export_one(
    target: ExportTarget,
    pool: &PgPool,
    output_dir: &Path,
) -> Result<()> {
    match target {
        ExportTarget::Masters => masters::export(pool, output_dir).await?,
        ExportTarget::Cards => cards::export(pool, output_dir).await?,
        ExportTarget::PersonPages => person_pages::export(pool, output_dir).await?,
        ExportTarget::WorkIndexes => work_indexes::export(pool, output_dir).await?,
        ExportTarget::PersonIndexes => person_indexes::export(pool, output_dir).await?,
        ExportTarget::Whatsnew => whatsnew::export(pool, output_dir).await?,
        ExportTarget::News => news::export(pool, output_dir).await?,
        ExportTarget::Top => top::export(pool, output_dir).await?,
        ExportTarget::WipWorkIndexes => wip_work_indexes::export(pool, output_dir).await?,
        ExportTarget::WipPersonIndexes => wip_person_indexes::export(pool, output_dir).await?,
        ExportTarget::PersonAllIndexes => person_all_indexes::export(pool, output_dir).await?,
        ExportTarget::ListInp => list_inp::export(pool, output_dir).await?,
    };
    Ok(())
}

/// Every export runs against a real database holding `tests/db/data.sql`, and each file
/// it writes is compared with the stored copy in `tests/golden/export/`.
///
/// `#[sqlx::test]` makes a fresh database per test on the server `DATABASE_URL` points to,
/// loads `db/schema.sql` (shinonome's schema) and the fixture, and drops it afterwards.
/// Run: `DATABASE_URL=postgres://localhost/postgres cargo test export_`.
/// After a deliberate change: `UPDATE_GOLDEN=1 DATABASE_URL=... cargo test export_`, then read the diff.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{check_golden, manifest, pin_today};

    #[sqlx::test(fixtures("../../../../../db/schema.sql", "../../../tests/db/data.sql"))]
    async fn export_matches_its_snapshots(pool: PgPool) -> Result<()> {
        pin_today();
        let dir = tempfile::TempDir::new()?;
        for &target in ExportTarget::value_variants() {
            export_one(target, &pool, dir.path()).await?;
        }

        let mut names: Vec<String> = fs::read_dir(dir.path())?
            .map(|e| e.map(|e| e.file_name().to_string_lossy().into_owned()))
            .collect::<std::io::Result<_>>()?;
        names.sort();
        assert!(!names.is_empty(), "the exports wrote no file");

        let golden = manifest("tests/golden/export");
        let failures: Vec<String> = names
            .iter()
            .filter_map(|name| {
                let actual =
                    fs::read_to_string(dir.path().join(name)).expect("an export file is UTF-8");
                check_golden(
                    name,
                    &golden.join(name),
                    &actual,
                    "UPDATE_GOLDEN=1 DATABASE_URL=... cargo test export_",
                )
            })
            .collect();
        assert!(
            failures.is_empty(),
            "export output differs from the snapshots:\n{}",
            failures.join("\n")
        );
        Ok(())
    }

    /// スナップショットを `UPDATE_GOLDEN=1` で作り直しても、NULL の経路が黙って消えないよう、
    /// 著者のいない作品と、定本のない作品が、NULL のまま出ることを直接確かめる。
    /// (sqlx は外部結合の列を NULL にならないと誤推定する。docs/sql.md)
    #[sqlx::test(fixtures("../../../../../db/schema.sql", "../../../tests/db/data.sql"))]
    async fn works_without_author_or_teihon_export_nulls(pool: PgPool) -> Result<()> {
        pin_today();
        let dir = tempfile::TempDir::new()?;
        work_indexes::export(&pool, dir.path()).await?;
        wip_work_indexes::export(&pool, dir.path()).await?;

        let work = |file: &str, id: i64| -> serde_json::Value {
            let text = fs::read_to_string(dir.path().join(file)).unwrap();
            text.lines()
                .flat_map(|line| {
                    let page: serde_json::Value = serde_json::from_str(line).unwrap();
                    page["works"].as_array().unwrap().clone()
                })
                .find(|w| w["id"] == id)
                .unwrap_or_else(|| panic!("work {id} is not in {file}"))
        };

        // 作品 2: 公開済みで、著者がいない。
        let published = work("work_indexes.jsonl", 2);
        assert!(published["person_id"].is_null());
        assert!(published["card_person_id"].is_null());
        assert!(published["author_text"].is_null());

        // 作品 6: 作業中で、著者も定本もいない。
        let wip = work("wip_work_indexes.jsonl", 6);
        assert!(wip["author_id"].is_null());
        assert!(wip["teihon_title"].is_null());
        assert!(wip["inputer_text"].is_null());
        Ok(())
    }

    /// 「著者」の定義は、検査と各ページのデータの SQL に、別々に書いてある (docs/sql.md)。
    /// 検査が名指す作品は、work_indexes で `card_person_id` が NULL の作品と同じでなければならない。
    #[sqlx::test(fixtures("../../../../../db/schema.sql", "../../../tests/db/data.sql"))]
    async fn the_author_check_agrees_with_the_pages_data(pool: PgPool) -> Result<()> {
        let today = pin_today();
        let dir = tempfile::TempDir::new()?;
        work_indexes::export(&pool, dir.path()).await?;

        let mut from_pages: Vec<i64> = fs::read_to_string(dir.path().join("work_indexes.jsonl"))?
            .lines()
            .flat_map(|line| {
                let page: serde_json::Value = serde_json::from_str(line).unwrap();
                page["works"].as_array().unwrap().clone()
            })
            .filter(|w| w["card_person_id"].is_null())
            .map(|w| w["id"].as_i64().unwrap())
            .collect();
        from_pages.sort();

        let from_check: Vec<i64> =
            sqlx::query_file!("queries/export/works_without_author.sql", today)
                .fetch_all(&pool)
                .await?
                .into_iter()
                .map(|w| w.id)
                .collect();
        assert_eq!(from_check, from_pages);
        assert!(
            !from_check.is_empty(),
            "the fixture must exercise the check"
        );
        Ok(())
    }

    #[sqlx::test(fixtures("../../../../../db/schema.sql", "../../../tests/db/data.sql"))]
    async fn a_published_work_without_an_author_stops_the_export(pool: PgPool) -> Result<()> {
        let today = pin_today();

        // The fixture has one: work 2 (an editor only). Work 6 has no author either, but it is
        // not published, and work 4 is dated after the base date.
        let err = checks::published_works_have_an_author(&pool, today)
            .await
            .unwrap_err()
            .to_string();
        assert!(err.contains("1 published work(s) have no author"), "{err}");
        assert!(err.contains("  2 作者不明の話"), "{err}");
        assert!(
            !err.contains("入力中") && !err.contains("著者なしの作業中"),
            "{err}"
        );

        sqlx::query("INSERT INTO work_people (work_id, person_id, role_id) VALUES (2, 101, 1)")
            .execute(&pool)
            .await?;
        checks::published_works_have_an_author(&pool, today).await
    }
}

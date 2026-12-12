use anyhow::{Context, Result};
use indicatif::MultiProgress;
use std::fs;

use super::BuildStats;
use super::runner;
use super::write_if_changed;
use crate::config::Config;
use crate::data::loader;
use crate::data::models::WhatsnewData;
use crate::generator::builder::whatsnew;
use crate::generator::site_paths;
use crate::generator::templates::TemplateRegistry;

pub fn build_whatsnew_internal(
    config: &Config,
    exported_date: chrono::NaiveDate,
    templates: &TemplateRegistry,
    stats: &BuildStats,
    multi: &MultiProgress,
) -> Result<()> {
    let whatsnew_path = config.data.directory.join("whatsnew.jsonl");
    if !whatsnew_path.exists() {
        println!("whatsnew.jsonl not found, skipping whatsnew generation");
        return Ok(());
    }

    let all_data: Vec<WhatsnewData> = loader::load_jsonl(&whatsnew_path)?;

    let pb = runner::styled_bar(multi, "whatsnew", "40.red/white", all_data.len() as u64);

    // 「最終更新日」は JSONL export 時刻 (= DB を読み出した時点) を表す。
    // build を再実行しても export し直さない限り表示が変わらない (idempotent)。
    let today = exported_date;

    // year_links は footer の年アーカイブリンク。WHATSNEW_FIRST_YEAR(1997)..前年を昇順で全て出す。
    let year_links: Vec<i32> =
        (crate::commands::WHATSNEW_FIRST_YEAR..chrono::Datelike::year(&today)).collect();

    let index_pages_dir = config.output.directory.join(site_paths::INDEX_PAGES_DIR);
    fs::create_dir_all(&index_pages_dir)?;

    runner::render_each(
        &all_data,
        &pb,
        stats,
        |s| &s.whatsnew_built,
        |data| {
            match data.year {
                None => {
                    // Current year -> index template
                    let ctx = whatsnew::build_whatsnew_index_context(data, &today, &year_links)?;
                    let html = templates.render("whatsnew/index", &ctx).with_context(|| {
                        format!(
                            "Failed to render whatsnew index page {}",
                            data.pagination.page
                        )
                    })?;
                    let filename = site_paths::whatsnew_index_filename(data.pagination.page);
                    write_if_changed(index_pages_dir.join(&filename), html)?;
                }
                Some(year) => {
                    // Past year -> year template
                    let ctx = whatsnew::build_whatsnew_year_context(data, &today)?;
                    let html = templates.render("whatsnew/year", &ctx).with_context(|| {
                        format!(
                            "Failed to render whatsnew year page {}/{}",
                            year, data.pagination.page
                        )
                    })?;
                    let filename = site_paths::whatsnew_year_filename(year, data.pagination.page);
                    write_if_changed(index_pages_dir.join(&filename), html)?;
                }
            }
            Ok(())
        },
        |data| format!("whatsnew {:?}/{}", data.year, data.pagination.page),
    );
    Ok(())
}

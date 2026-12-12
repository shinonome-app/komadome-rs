use anyhow::{Context, Result};
use indicatif::MultiProgress;
use std::fs;

use super::BuildStats;
use super::runner;
use super::write_if_changed;
use crate::config::Config;
use crate::data::loader;
use crate::data::models::NewsData;
use crate::generator::builder::soramoyou;
use crate::generator::site_paths;
use crate::generator::templates::TemplateRegistry;

pub fn build_soramoyou_internal(
    config: &Config,
    exported_date: chrono::NaiveDate,
    templates: &TemplateRegistry,
    stats: &BuildStats,
    multi: &MultiProgress,
) -> Result<()> {
    let news_path = config.data.directory.join("news.jsonl");
    if !news_path.exists() {
        println!("news.jsonl not found, skipping soramoyou generation");
        return Ok(());
    }

    let all_data: Vec<NewsData> = loader::load_jsonl(&news_path)?;

    let pb = runner::styled_bar(multi, "soramoyou", "40.blue/white", all_data.len() as u64);

    let current_year = chrono::Datelike::year(&exported_date);
    let soramoyou_dir = config.output.directory.join(site_paths::SORAMOYOU_DIR);
    fs::create_dir_all(&soramoyou_dir)?;

    runner::render_each(
        &all_data,
        &pb,
        stats,
        |s| &s.soramoyou_built,
        |data| {
            if data.year == current_year {
                // Current year -> index template
                let ctx = soramoyou::build_soramoyou_index_context(data, current_year)?;
                let html = templates
                    .render("soramoyou/index", &ctx)
                    .with_context(|| "Failed to render soramoyou index page")?;
                let filename = site_paths::soramoyou_index_filename();
                write_if_changed(soramoyou_dir.join(&filename), &html)?;
                // Also write as soramoyou{year}.html for the current year
                let year_filename = site_paths::soramoyou_year_filename(data.year);
                write_if_changed(soramoyou_dir.join(&year_filename), html)?;
            } else {
                // Past year -> year template
                let ctx = soramoyou::build_soramoyou_year_context(data)?;
                let html = templates.render("soramoyou/year", &ctx).with_context(|| {
                    format!("Failed to render soramoyou year page {}", data.year)
                })?;
                let filename = site_paths::soramoyou_year_filename(data.year);
                write_if_changed(soramoyou_dir.join(&filename), html)?;
            }
            Ok(())
        },
        |data| format!("soramoyou {}", data.year),
    );
    Ok(())
}

mod assets;
mod cards;
mod list_inp;
mod output;
mod people;
mod person_indexes;
mod runner;
mod soramoyou;
mod static_pages;
mod whatsnew;
mod wip;
mod work_indexes;

use output::write_if_changed;

use anyhow::{Result, ensure};
use indicatif::MultiProgress;
use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use crate::cli::{
    BuildArgs, CardsArgs, IndexType, IndexesArgs, PeopleArgs, SoramoyouArgs, WhatsnewArgs,
};
use crate::config::Config;
use crate::data::export_info::ExportInfo;
use crate::generator::templates::TemplateRegistry;

/// Build statistics
#[derive(Debug, Default)]
pub struct BuildStats {
    pub cards_built: AtomicUsize,
    pub people_built: AtomicUsize,
    pub indexes_built: AtomicUsize,
    pub whatsnew_built: AtomicUsize,
    pub soramoyou_built: AtomicUsize,
    pub wip_built: AtomicUsize,
    pub errors: AtomicUsize,
}

impl BuildStats {
    pub fn total(&self) -> usize {
        self.cards_built.load(Ordering::Relaxed)
            + self.people_built.load(Ordering::Relaxed)
            + self.indexes_built.load(Ordering::Relaxed)
            + self.whatsnew_built.load(Ordering::Relaxed)
            + self.soramoyou_built.load(Ordering::Relaxed)
            + self.wip_built.load(Ordering::Relaxed)
    }

    /// Fails if a page could not be built. Each one was reported when it failed, and the
    /// other pages are written all the same; what must not happen is that the command
    /// succeeds, since `deploy/run-build.sh` would then publish a site in which that page
    /// is stale or missing, and nothing would say so.
    pub fn finish(&self) -> Result<()> {
        let errors = self.errors.load(Ordering::Relaxed);
        ensure!(
            errors == 0,
            "{errors} page(s) could not be built (each is reported above)"
        );
        Ok(())
    }
}

pub fn run(config: &Config, args: BuildArgs) -> Result<()> {
    let jobs = args.jobs.unwrap_or(config.build.default_jobs);
    rayon::ThreadPoolBuilder::new()
        .num_threads(jobs)
        .build_global()
        .ok();

    let start = Instant::now();
    println!("Building all pages with {jobs} threads...\n");

    let stats = build_site(config)?;

    let elapsed = start.elapsed();
    println!("\n========================================");
    println!(
        "Build complete! {} pages in {:.2}s ({:.0} pages/sec)",
        stats.total(),
        elapsed.as_secs_f64(),
        stats.total() as f64 / elapsed.as_secs_f64()
    );

    if stats.errors.load(Ordering::Relaxed) > 0 {
        println!("  {} errors occurred", stats.errors.load(Ordering::Relaxed));
    }

    stats.finish()
}

/// Builds every page of the site from the exported data. A page that cannot be built is
/// reported and counted in `errors`, and the build goes on with the others.
fn build_site(config: &Config) -> Result<BuildStats> {
    // The export date (not the clock) is the build's "today".
    let exported_date = export_date(config)?;
    println!("  Export date: {exported_date}\n");

    // Load templates
    println!(
        "Loading templates from {}...",
        config.templates.directory.display()
    );
    let templates = TemplateRegistry::load(&config.templates.directory)?;
    println!("  {} templates loaded.\n", templates.names().count());

    // Prepare output directory
    fs::create_dir_all(&config.output.directory)?;

    let stats = BuildStats::default();
    let multi = MultiProgress::new();

    // Build cards
    cards::build_cards_internal(config, &templates, &stats, &multi)?;

    // Build people
    people::build_people_internal(config, &templates, &stats, &multi)?;

    // Build indexes
    work_indexes::build_work_indexes_internal(config, &templates, &stats, &multi)?;
    person_indexes::build_person_indexes_internal(config, &templates, &stats, &multi)?;

    // Build whatsnew
    whatsnew::build_whatsnew_internal(config, exported_date, &templates, &stats, &multi)?;

    // Build soramoyou
    soramoyou::build_soramoyou_internal(config, exported_date, &templates, &stats, &multi)?;

    // Build static pages (index_top, index_all)
    static_pages::build_static_pages_internal(config, &templates)?;

    // Build top page (index.html)
    static_pages::build_top_internal(config, &templates)?;

    // Build WIP pages
    wip::build_wip_work_indexes_internal(config, &templates, &stats, &multi)?;
    wip::build_wip_person_indexes_internal(config, &templates, &stats)?;
    wip::build_person_all_indexes_internal(config, &templates, &stats)?;
    list_inp::build_list_inp_internal(config, &templates, &stats, &multi)?;

    // Copy assets
    assets::copy_assets(config)?;

    // 404.html は Ruby (komadome) では生成しないため、互換性維持のためここでは呼ばない。
    // 静的配信に必要なら nginx 等のレイヤーで補う。

    multi.clear()?;

    Ok(stats)
}

pub fn run_cards(config: &Config, args: CardsArgs) -> Result<()> {
    let jobs = args.jobs.unwrap_or(config.build.default_jobs);
    rayon::ThreadPoolBuilder::new()
        .num_threads(jobs)
        .build_global()
        .ok();

    let start = Instant::now();

    // Load templates
    let templates = TemplateRegistry::load(&config.templates.directory)?;

    // Prepare output directory
    fs::create_dir_all(&config.output.directory)?;

    let stats = BuildStats::default();
    let multi = MultiProgress::new();

    if let Some(work_id) = args.work_id {
        cards::build_single_card(config, &templates, work_id)?;
        println!("Built card for work {work_id}");
    } else {
        cards::build_cards_internal(config, &templates, &stats, &multi)?;
        multi.clear()?;

        let elapsed = start.elapsed();
        println!(
            "\nBuilt {} cards in {:.2}s",
            stats.cards_built.load(Ordering::Relaxed),
            elapsed.as_secs_f64()
        );
    }

    stats.finish()
}

pub fn run_people(config: &Config, args: PeopleArgs) -> Result<()> {
    let jobs = args.jobs.unwrap_or(config.build.default_jobs);
    rayon::ThreadPoolBuilder::new()
        .num_threads(jobs)
        .build_global()
        .ok();

    let start = Instant::now();

    // Load templates
    let templates = TemplateRegistry::load(&config.templates.directory)?;

    // Prepare output directory
    fs::create_dir_all(&config.output.directory)?;

    let stats = BuildStats::default();
    let multi = MultiProgress::new();

    if let Some(person_id) = args.person_id {
        people::build_single_person(config, &templates, person_id)?;
        println!("Built page for person {person_id}");
    } else {
        people::build_people_internal(config, &templates, &stats, &multi)?;
        multi.clear()?;

        let elapsed = start.elapsed();
        println!(
            "\nBuilt {} person pages in {:.2}s",
            stats.people_built.load(Ordering::Relaxed),
            elapsed.as_secs_f64()
        );
    }

    stats.finish()
}

pub fn run_indexes(config: &Config, args: IndexesArgs) -> Result<()> {
    let jobs = args.jobs.unwrap_or(config.build.default_jobs);
    rayon::ThreadPoolBuilder::new()
        .num_threads(jobs)
        .build_global()
        .ok();

    let start = Instant::now();
    let index_type = args.r#type;
    println!(
        "Building {} indexes with {jobs} threads...",
        index_type.label()
    );

    // Load templates
    let templates = TemplateRegistry::load(&config.templates.directory)?;

    // Prepare output directory
    fs::create_dir_all(&config.output.directory)?;

    let stats = BuildStats::default();
    let multi = MultiProgress::new();

    if matches!(index_type, IndexType::Works | IndexType::All) {
        work_indexes::build_work_indexes_internal(config, &templates, &stats, &multi)?;
    }
    if matches!(index_type, IndexType::People | IndexType::All) {
        person_indexes::build_person_indexes_internal(config, &templates, &stats, &multi)?;
    }

    multi.clear()?;

    let elapsed = start.elapsed();
    println!(
        "\nBuilt {} index pages in {:.2}s",
        stats.indexes_built.load(Ordering::Relaxed),
        elapsed.as_secs_f64()
    );

    stats.finish()
}

pub fn run_whatsnew(config: &Config, args: WhatsnewArgs) -> Result<()> {
    let jobs = args.jobs.unwrap_or(config.build.default_jobs);
    rayon::ThreadPoolBuilder::new()
        .num_threads(jobs)
        .build_global()
        .ok();

    let start = Instant::now();
    println!("Building whatsnew pages with {jobs} threads...");

    // Load the export date and templates
    let exported_date = export_date(config)?;
    let templates = TemplateRegistry::load(&config.templates.directory)?;

    // Prepare output directory
    fs::create_dir_all(&config.output.directory)?;

    let stats = BuildStats::default();
    let multi = MultiProgress::new();

    whatsnew::build_whatsnew_internal(config, exported_date, &templates, &stats, &multi)?;
    multi.clear()?;

    let elapsed = start.elapsed();
    println!(
        "\nBuilt {} whatsnew pages in {:.2}s",
        stats.whatsnew_built.load(Ordering::Relaxed),
        elapsed.as_secs_f64()
    );

    stats.finish()
}

pub fn run_soramoyou(config: &Config, args: SoramoyouArgs) -> Result<()> {
    let jobs = args.jobs.unwrap_or(config.build.default_jobs);
    rayon::ThreadPoolBuilder::new()
        .num_threads(jobs)
        .build_global()
        .ok();

    let start = Instant::now();
    println!("Building soramoyou pages with {jobs} threads...");

    // Load the export date and templates
    let exported_date = export_date(config)?;
    let templates = TemplateRegistry::load(&config.templates.directory)?;

    // Prepare output directory
    fs::create_dir_all(&config.output.directory)?;

    let stats = BuildStats::default();
    let multi = MultiProgress::new();

    soramoyou::build_soramoyou_internal(config, exported_date, &templates, &stats, &multi)?;
    multi.clear()?;

    let elapsed = start.elapsed();
    println!(
        "\nBuilt {} soramoyou pages in {:.2}s",
        stats.soramoyou_built.load(Ordering::Relaxed),
        elapsed.as_secs_f64()
    );

    stats.finish()
}

/// The date the JSONL files were exported (`masters.json`): the build's "today".
fn export_date(config: &Config) -> Result<chrono::NaiveDate> {
    Ok(ExportInfo::load(&config.data.directory.join("masters.json"))?.date())
}

/// The exports and the build against a real database holding `tests/db/data.sql`.
///
/// Run: `DATABASE_URL=postgres://localhost/postgres cargo test build::`.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::ExportTarget;
    use crate::commands::export;
    use crate::config::{BuildConfig, DataConfig, OutputConfig, TemplatesConfig};
    use crate::test_support::{manifest, pin_today};
    use clap::ValueEnum;
    use sqlx::PgPool;
    use std::path::Path;

    fn config(data: &Path, output: &Path) -> Config {
        Config {
            output: OutputConfig {
                directory: output.to_path_buf(),
                main_site_url: "https://www.aozora.gr.jp".to_string(),
            },
            templates: TemplatesConfig {
                directory: manifest("../../templates"),
            },
            data: DataConfig {
                directory: data.to_path_buf(),
            },
            build: BuildConfig { default_jobs: 2 },
            database: None,
            assets: None,
        }
    }

    async fn export_all(pool: &PgPool, data: &Path) -> Result<()> {
        for &target in ExportTarget::value_variants() {
            export::export_one(target, pool, data).await?;
        }
        Ok(())
    }

    /// A page that cannot be built does not stop the others, but the build fails: the
    /// fixture's published work without an author (exported here without the check that
    /// refuses it) has no card URL, so the three pages that link to it cannot be built.
    #[sqlx::test(fixtures("../../../../../db/schema.sql", "../../../tests/db/data.sql"))]
    async fn a_page_that_cannot_be_built_fails_the_build(pool: PgPool) -> Result<()> {
        pin_today();
        let data = tempfile::TempDir::new()?;
        let output = tempfile::TempDir::new()?;
        export_all(&pool, data.path()).await?;

        let stats = build_site(&config(data.path(), output.path()))?;
        assert_eq!(stats.errors.load(Ordering::Relaxed), 3);
        assert!(stats.total() > 0, "the other pages are still built");
        let err = stats.finish().unwrap_err().to_string();
        assert!(err.contains("3 page(s) could not be built"), "{err}");
        Ok(())
    }
}

use anyhow::{Context, Result};
use indicatif::MultiProgress;
use std::fs;

use super::BuildStats;
use super::runner;
use super::write_if_changed;
use crate::config::Config;
use crate::data::loader::{find_jsonl, load_jsonl};
use crate::data::models::PersonPageData;
use crate::generator::builder::person;
use crate::generator::site_paths;
use crate::generator::templates::TemplateRegistry;

pub fn build_people_internal(
    config: &Config,
    templates: &TemplateRegistry,
    stats: &BuildStats,
    multi: &MultiProgress,
) -> Result<()> {
    let people_path = config.data.directory.join("person_pages.jsonl");
    if !people_path.exists() {
        println!("person_pages.jsonl not found, skipping person generation");
        return Ok(());
    }

    // Read all people into memory for parallel processing.
    // person_id=0 ("著者なし" placeholder) は public 公開対象から除外する。
    let mut people: Vec<PersonPageData> = load_jsonl(&people_path)?;
    people.retain(|p| p.person.id != 0);

    let pb = runner::styled_bar(multi, "people", "40.green/white", people.len() as u64);

    runner::render_each(
        &people,
        &pb,
        stats,
        |s| &s.people_built,
        |person_data| build_person(config, templates, person_data),
        |person_data| format!("person {}", person_data.person.id),
    );
    Ok(())
}

fn build_person(
    config: &Config,
    templates: &TemplateRegistry,
    data: &PersonPageData,
) -> Result<()> {
    let ctx = person::build_person_context(data)?;

    let html = templates
        .render("people/show", &ctx)
        .with_context(|| format!("Failed to render person {}", data.person.id))?;

    let output_path = config
        .output
        .directory
        .join(site_paths::INDEX_PAGES_DIR)
        .join(site_paths::person_page_filename(data.person.id));

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    write_if_changed(&output_path, html)?;

    Ok(())
}

pub fn build_single_person(
    config: &Config,
    templates: &TemplateRegistry,
    person_id: i64,
) -> Result<()> {
    let people_path = config.data.directory.join("person_pages.jsonl");

    let person_data: PersonPageData =
        find_jsonl(&people_path, |p: &PersonPageData| p.person.id == person_id)?
            .with_context(|| format!("Person not found: {person_id}"))?;

    build_person(config, templates, &person_data)
}

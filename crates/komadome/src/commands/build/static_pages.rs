use anyhow::{Context, Result};
use std::fs;

use super::write_if_changed;
use crate::config::Config;
use crate::data::loader;
use crate::data::models::{PersonAllIndexData, TopPageData, WipPersonIndexData};
use crate::generator::builder::{person_all_index, static_pages, top, wip_person_index};
use crate::generator::site_paths;
use crate::generator::templates::TemplateRegistry;

pub fn build_static_pages_internal(config: &Config, templates: &TemplateRegistry) -> Result<()> {
    let index_pages_dir = config.output.directory.join(site_paths::INDEX_PAGES_DIR);
    fs::create_dir_all(&index_pages_dir)?;

    // index_top.html
    let ctx = static_pages::build_index_top_context()?;
    let html = templates
        .render("indexes/top", &ctx)
        .with_context(|| "Failed to render index_top page")?;
    write_if_changed(index_pages_dir.join(site_paths::INDEX_TOP_PAGE), html)?;

    // index_all.html
    let ctx = static_pages::build_index_all_context()?;
    let html = templates
        .render("indexes/all", &ctx)
        .with_context(|| "Failed to render index_all page")?;
    write_if_changed(index_pages_dir.join(site_paths::INDEX_ALL_PAGE), html)?;

    // person_all.html (公開中 consolidated) と person_all_all.html (登録全作家 consolidated)
    let person_all_path = config.data.directory.join("person_all_indexes.jsonl");
    if person_all_path.exists() {
        let all_data: Vec<PersonAllIndexData> = loader::load_jsonl(&person_all_path)?;

        let ctx = person_all_index::build_person_all_consolidated_context(&all_data)?;
        let html = templates
            .render("indexes/person_all_consolidated", &ctx)
            .with_context(|| "Failed to render person_all consolidated page")?;
        write_if_changed(index_pages_dir.join(site_paths::PERSON_ALL_PAGE), html)?;

        let ctx = person_all_index::build_person_all_all_context(&all_data)?;
        let html = templates
            .render("indexes/person_all_all", &ctx)
            .with_context(|| "Failed to render person_all_all page")?;
        write_if_changed(index_pages_dir.join(site_paths::PERSON_ALL_ALL_PAGE), html)?;
    }

    // person_inp_all.html (consolidated WIP all-authors page)
    let wip_person_path = config.data.directory.join("wip_person_indexes.jsonl");
    if wip_person_path.exists() {
        let all_data: Vec<WipPersonIndexData> = loader::load_jsonl(&wip_person_path)?;
        let ctx = wip_person_index::build_wip_person_consolidated_context(&all_data)?;
        let html = templates
            .render("indexes/person_inp_all_consolidated", &ctx)
            .with_context(|| "Failed to render person_inp_all consolidated page")?;
        write_if_changed(index_pages_dir.join(site_paths::PERSON_INP_ALL_PAGE), html)?;
    }

    println!(
        "Built static pages: index_top.html, index_all.html, person_all.html, person_all_all.html, person_inp_all.html"
    );
    Ok(())
}

pub fn build_top_internal(
    config: &Config,
    exported_date: time::Date,
    templates: &TemplateRegistry,
) -> Result<()> {
    let top_path = config.data.directory.join("top.json");
    if !top_path.exists() {
        println!("top.json not found, skipping top page generation");
        return Ok(());
    }

    let data: TopPageData = {
        let file = std::fs::File::open(&top_path)?;
        serde_json::from_reader(std::io::BufReader::new(file))?
    };

    // The fragment edited in the shinonome admin is people's text: if it does not render, say so
    // and let the page show its default body (`/top/body`) rather than fail the whole build.
    let current_year = exported_date.year();
    let editable_content_html = match top::render_editable_content(&data, current_year) {
        Ok(html) => html.unwrap_or_default(),
        Err(e) => {
            eprintln!("WARN: editable_content render failed; falling back to /top/body: {e}");
            String::new()
        }
    };
    let ctx = top::build_top_context(&data, &editable_content_html, current_year)?;
    let html = templates
        .render("top/index", &ctx)
        .with_context(|| "Failed to render top page")?;

    let output_path = config.output.directory.join(site_paths::TOP_PAGE);
    write_if_changed(&output_path, html)?;

    println!("Built top page: index.html");
    Ok(())
}

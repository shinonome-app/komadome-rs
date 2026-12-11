//! Snapshot tests: every template, rendered from the fixture data, against a
//! stored copy of its HTML (`tests/golden/`).
//!
//! These replace the Ruby build as the reference for the output. When a change
//! is meant to alter a page, regenerate the copies and read the diff:
//!
//!     UPDATE_GOLDEN=1 cargo test snapshots
//!
//! `every_template_has_a_snapshot` fails when a template is added without a case.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use chrono::NaiveDate;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::builder::{
    card, list_inp, person, person_all_index, person_index, soramoyou, static_pages, top, whatsnew,
    wip_person_index, wip_work_index, work_index,
};
use super::contracts::ContractRegistry;
use super::templates::TemplateRegistry;
use crate::data::masters::Masters;
use crate::data::models::{
    CardData, ListInpData, NewsData, PersonAllIndexData, PersonIndexData, PersonPageData,
    TopPageData, WhatsnewData, WipPersonIndexData, WipWorkIndexData, WorkIndexData,
};

fn manifest(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

fn fixture<T: DeserializeOwned>(name: &str) -> T {
    let path = manifest("tests/fixtures").join(name);
    let content = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    serde_json::from_str(&content).unwrap_or_else(|e| panic!("cannot parse {name}: {e}"))
}

/// The fixed "today" of the snapshots, so that nothing depends on the clock.
fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2024, 6, 15).unwrap()
}

/// One page of each template: the template name and the context built from the fixtures.
fn cases() -> Result<Vec<(&'static str, Value)>> {
    let masters = Masters::load(&manifest("tests/fixtures/masters_data.json"))?;
    let site = "https://www.aozora.gr.jp";
    let year_links: Vec<i32> = (1997..2024).collect();

    let whatsnew_index: WhatsnewData = fixture("whatsnew_data.json");
    let mut whatsnew_year = whatsnew_index.clone();
    whatsnew_year.year = Some(2023);

    let person_all: PersonAllIndexData = fixture("person_all_index_data.json");
    let wip_person: WipPersonIndexData = fixture("wip_person_index_data.json");
    let news: NewsData = fixture("news_data.json");

    Ok(vec![
        (
            "cards/show",
            card::build_card_context(&fixture::<CardData>("card_data.json"), &masters, site)?,
        ),
        (
            "people/show",
            person::build_person_context(&fixture::<PersonPageData>("person_page_data.json"))?,
        ),
        (
            "indexes/people",
            person_index::build_person_index_context(&fixture::<PersonIndexData>(
                "person_index_data.json",
            ))?,
        ),
        (
            "indexes/works",
            work_index::build_work_index_context(&fixture::<WorkIndexData>(
                "work_index_data.json",
            ))?,
        ),
        (
            "indexes/list_inp",
            list_inp::build_list_inp_context(&fixture::<ListInpData>("list_inp_data.json"))?,
        ),
        (
            "indexes/wip_works",
            wip_work_index::build_wip_work_index_context(&fixture::<WipWorkIndexData>(
                "wip_work_index_data.json",
            ))?,
        ),
        (
            "indexes/wip_people",
            wip_person_index::build_wip_person_index_context(&wip_person)?,
        ),
        (
            "indexes/person_all_index",
            person_all_index::build_person_all_index_context(&person_all)?,
        ),
        (
            "indexes/person_all_consolidated",
            person_all_index::build_person_all_consolidated_context(std::slice::from_ref(
                &person_all,
            ))?,
        ),
        (
            "indexes/person_all_all",
            person_all_index::build_person_all_all_context(std::slice::from_ref(&person_all))?,
        ),
        (
            "indexes/person_inp_all_consolidated",
            wip_person_index::build_wip_person_consolidated_context(std::slice::from_ref(
                &wip_person,
            ))?,
        ),
        ("indexes/top", static_pages::build_index_top_context()?),
        ("indexes/all", static_pages::build_index_all_context()?),
        (
            "top/index",
            top::build_top_context(&fixture::<TopPageData>("top_page_data.json"))?,
        ),
        (
            "whatsnew/index",
            whatsnew::build_whatsnew_index_context(&whatsnew_index, &today(), &year_links)?,
        ),
        (
            "whatsnew/year",
            whatsnew::build_whatsnew_year_context(&whatsnew_year, &today())?,
        ),
        (
            "soramoyou/index",
            soramoyou::build_soramoyou_index_context(&news, 2025)?,
        ),
        (
            "soramoyou/year",
            soramoyou::build_soramoyou_year_context(&news)?,
        ),
    ])
}

fn golden_path(template: &str) -> PathBuf {
    manifest("tests/golden").join(format!("{}.html", template.replace('/', "__")))
}

/// The first line that differs, for a readable failure.
fn first_difference(expected: &str, actual: &str) -> String {
    for (i, (e, a)) in expected.lines().zip(actual.lines()).enumerate() {
        if e != a {
            return format!("line {}:\n  stored: {e}\n  now:    {a}", i + 1);
        }
    }
    format!(
        "one output is a prefix of the other ({} vs {} lines)",
        expected.lines().count(),
        actual.lines().count()
    )
}

#[test]
fn pages_match_their_snapshots() -> Result<()> {
    let registry = TemplateRegistry::load(&manifest("../../templates"))?;
    let update = std::env::var_os("UPDATE_GOLDEN").is_some();
    let mut failures = Vec::new();

    for (template, ctx) in cases()? {
        let html = registry
            .render(template, &ctx)
            .with_context(|| format!("rendering {template}"))?;
        let path = golden_path(template);

        if update {
            std::fs::create_dir_all(path.parent().unwrap())?;
            std::fs::write(&path, &html)?;
            continue;
        }
        match std::fs::read_to_string(&path) {
            Ok(expected) if expected == html => {}
            Ok(expected) => failures.push(format!(
                "{template}: {}",
                first_difference(&expected, &html)
            )),
            Err(_) => failures.push(format!(
                "{template}: no snapshot at {} (UPDATE_GOLDEN=1 cargo test snapshots)",
                path.display()
            )),
        }
    }

    assert!(
        failures.is_empty(),
        "output differs from the snapshots (UPDATE_GOLDEN=1 cargo test snapshots, then read the diff):\n{}",
        failures.join("\n")
    );
    Ok(())
}

#[test]
fn every_template_has_a_snapshot() -> Result<()> {
    let covered: BTreeSet<String> = cases()?.into_iter().map(|(t, _)| t.to_string()).collect();
    let dir = manifest("../../templates");
    let missing: Vec<String> = super::find_files_with_ext(&dir, "ntzr")?
        .iter()
        .filter_map(|p| {
            let rel = p
                .strip_prefix(&dir)
                .ok()?
                .to_string_lossy()
                .replace('\\', "/");
            let name = rel.trim_end_matches(".ntzr").to_string();
            // `_name.ntzr` files are partials, rendered through the pages that include them.
            let is_partial = name.rsplit('/').next().is_some_and(|f| f.starts_with('_'));
            (!is_partial && !covered.contains(&name)).then_some(name)
        })
        .collect();
    assert!(
        missing.is_empty(),
        "templates without a snapshot case: {missing:?}"
    );
    Ok(())
}

/// The data each page is rendered from must satisfy the page's contract
/// (`contracts/<template>.ntzc`): every key the contract lists is present, with the
/// listed type. Keys the contract does not list are allowed here; a template that reads
/// one is caught by `komadome validate` (CI runs it).
#[test]
fn contexts_satisfy_their_contracts() -> Result<()> {
    let contracts = ContractRegistry::load(&manifest("../../contracts"))?;
    let mut failures = Vec::new();

    for (template, ctx) in cases()? {
        let Some(contract) = contracts.get(template) else {
            failures.push(format!("{template}: no contract"));
            continue;
        };
        if let Err(e) = natsuzora_contract::validate(contract, &ctx) {
            failures.push(format!("{template}: {e}"));
        }
    }

    assert!(
        failures.is_empty(),
        "contexts that break their contracts:\n{}",
        failures.join("\n")
    );
    Ok(())
}

#[test]
fn every_contract_has_a_case() -> Result<()> {
    let contracts = ContractRegistry::load(&manifest("../../contracts"))?;
    let covered: BTreeSet<&str> = cases()?.into_iter().map(|(t, _)| t).collect();
    let missing: Vec<&String> = contracts
        .names()
        .filter(|name| !covered.contains(name.as_str()))
        .collect();
    assert!(missing.is_empty(), "contracts without a case: {missing:?}");
    Ok(())
}

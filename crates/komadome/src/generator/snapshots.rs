//! Snapshot tests: every template, rendered from the fixture data, against a
//! stored copy of its HTML (`tests/golden/`).
//!
//! These replace the Ruby build as the reference for the output. When a change
//! is meant to alter a page, regenerate the copies and read the diff:
//!
//!     UPDATE_GOLDEN=1 cargo test snapshots
//!
//! `every_template_has_a_snapshot` fails when a template is added without a case, and
//! `every_block_is_rendered_by_a_case` when a block of a template (`if`, `unless`,
//! `each`, `else`) is rendered by none of them: a page of each template is not enough,
//! since a pager, a copyright notice or a link to the XHTML file is only on some pages.
//! A case that exists for such a block is a variant, `template--variant`, built from the
//! same fixture as the template's first case.

use std::collections::BTreeSet;
use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::de::DeserializeOwned;
use serde_json::Value;
use time::Date;

use super::builder::{
    card, list_inp, person, person_all_index, person_index, soramoyou, static_pages, top, whatsnew,
    wip_person_index, wip_work_index, work_index,
};
use super::contracts::ContractRegistry;
use super::templates::TemplateRegistry;
use crate::data::models::{
    CardData, ListInpData, NewsData, Pagination, PersonAllIndexData, PersonIndexData,
    PersonPageData, TopPageData, WhatsnewData, WipPersonIndexData, WipWorkIndexData, WorkIndexData,
};
use crate::test_support::{check_golden, manifest};

fn fixture<T: DeserializeOwned>(name: &str) -> T {
    let path = manifest("tests/fixtures").join(name);
    let content = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    serde_json::from_str(&content).unwrap_or_else(|e| panic!("cannot parse {name}: {e}"))
}

/// The fixed "today" of the snapshots, so that nothing depends on the clock.
fn today() -> Date {
    crate::dates::ymd(2024, 6, 15)
}

/// A page to render: the name of its snapshot, its template and the context.
struct Case {
    /// The template's name, or `template--variant`.
    name: String,
    template: &'static str,
    ctx: Value,
}

fn case(template: &'static str, ctx: Value) -> Case {
    Case {
        name: template.to_string(),
        template,
        ctx,
    }
}

fn variant(template: &'static str, variant: &str, ctx: Value) -> Case {
    Case {
        name: format!("{template}--{variant}"),
        template,
        ctx,
    }
}

/// A page in the middle of many (the pager has both links and gaps) and the last one.
const MIDDLE: Pagination = Pagination {
    page: 10,
    total_pages: 20,
};
const LAST: Pagination = Pagination {
    page: 20,
    total_pages: 20,
};

/// The pages: one of each template, built from the fixtures, and the variants that
/// reach the blocks the first one does not.
fn cases() -> Result<Vec<Case>> {
    let site = "https://www.aozora.gr.jp";
    let year_links: Vec<i32> = (1997..2024).collect();

    let card_data: CardData = fixture("card_data.json");
    let person_page: PersonPageData = fixture("person_page_data.json");
    let person_index: PersonIndexData = fixture("person_index_data.json");
    let work_index: WorkIndexData = fixture("work_index_data.json");
    let list_inp_data: ListInpData = fixture("list_inp_data.json");
    let wip_work: WipWorkIndexData = fixture("wip_work_index_data.json");
    let top_data: TopPageData = fixture("top_page_data.json");

    let whatsnew_index: WhatsnewData = fixture("whatsnew_data.json");
    let mut whatsnew_year = whatsnew_index.clone();
    whatsnew_year.year = Some(2023);

    let person_all: PersonAllIndexData = fixture("person_all_index_data.json");
    let wip_person: WipPersonIndexData = fixture("wip_person_index_data.json");
    let news: NewsData = fixture("news_data.json");

    let mut cases = vec![
        case("cards/show", card::build_card_context(&card_data, site)?),
        case("people/show", person::build_person_context(&person_page)?),
        case(
            "indexes/people",
            person_index::build_person_index_context(&person_index)?,
        ),
        case(
            "indexes/works",
            work_index::build_work_index_context(&work_index)?,
        ),
        case(
            "indexes/list_inp",
            list_inp::build_list_inp_context(&list_inp_data)?,
        ),
        case(
            "indexes/wip_works",
            wip_work_index::build_wip_work_index_context(&wip_work)?,
        ),
        case(
            "indexes/wip_people",
            wip_person_index::build_wip_person_index_context(&wip_person)?,
        ),
        case(
            "indexes/person_all_index",
            person_all_index::build_person_all_index_context(&person_all)?,
        ),
        case(
            "indexes/person_all_consolidated",
            person_all_index::build_person_all_consolidated_context(std::slice::from_ref(
                &person_all,
            ))?,
        ),
        case(
            "indexes/person_all_all",
            person_all_index::build_person_all_all_context(std::slice::from_ref(&person_all))?,
        ),
        case(
            "indexes/person_inp_all_consolidated",
            wip_person_index::build_wip_person_consolidated_context(std::slice::from_ref(
                &wip_person,
            ))?,
        ),
        case("indexes/top", static_pages::build_index_top_context()?),
        case("indexes/all", static_pages::build_index_all_context()?),
        case(
            "top/index",
            top::build_top_context(&top_data, "", today().year())?,
        ),
        case(
            "whatsnew/index",
            whatsnew::build_whatsnew_index_context(&whatsnew_index, &today(), &year_links)?,
        ),
        case(
            "whatsnew/year",
            whatsnew::build_whatsnew_year_context(&whatsnew_year, &today())?,
        ),
        case(
            "soramoyou/index",
            soramoyou::build_soramoyou_index_context(&news, 2025)?,
        ),
        case(
            "soramoyou/year",
            soramoyou::build_soramoyou_year_context(&news)?,
        ),
    ];

    // A card of a work under copyright, with an XHTML file, a second book and a second person.
    let mut card_full = card_data.clone();
    let mut html_file = card_full.workfiles[0].clone();
    html_file.id = 2;
    html_file.filename = Some("12345_67890.html".to_string());
    html_file.filetype = Some("XHTMLファイル".to_string());
    html_file.filetype_id = 3;
    html_file.is_html = true;
    html_file.compresstype = Some("なし".to_string());
    card_full.workfiles.push(html_file);
    let mut second_book = card_full.original_books[0].clone();
    second_book.title = "Parent Book".to_string();
    second_book.booktype = Some("底本の親本".to_string());
    second_book.booktype_id = Some(2);
    card_full.original_books.push(second_book);
    let mut translator = card_full.work_people_details[0].clone();
    translator.role_name = "翻訳者".to_string();
    translator.person_id = 200;
    translator.name = "Translator Name".to_string();
    translator.name_kana = "ホンヤク メイ".to_string();
    translator.name_en = None;
    translator.died_on = Some("2010-05-05".to_string());
    translator.copyright_flag = true;
    card_full.work_people_details.push(translator);
    cases.push(variant(
        "cards/show",
        "copyright-and-xhtml",
        card::build_card_context(&card_full, site)?,
    ));

    // A person under copyright, with works in progress.
    let mut person_wip = person_page.clone();
    person_wip.person.copyright_flag = true;
    let mut in_progress = person_wip.works[0].clone();
    in_progress.id = 54321;
    in_progress.title = "Work in Progress".to_string();
    person_wip.unpublished_works.push(in_progress);
    cases.push(variant(
        "people/show",
        "copyright-and-in-progress",
        person::build_person_context(&person_wip)?,
    ));

    // The lists of people, with a person under copyright.
    let mut person_index_c = person_index.clone();
    person_index_c.sections[0].people[0].copyright_flag = true;
    cases.push(variant(
        "indexes/people",
        "copyright",
        person_index::build_person_index_context(&person_index_c)?,
    ));
    let mut person_all_c = person_all.clone();
    person_all_c.sections[0].people[0].copyright_flag = true;
    cases.push(variant(
        "indexes/person_all_index",
        "copyright",
        person_all_index::build_person_all_index_context(&person_all_c)?,
    ));
    cases.push(variant(
        "indexes/person_all_consolidated",
        "copyright",
        person_all_index::build_person_all_consolidated_context(std::slice::from_ref(
            &person_all_c,
        ))?,
    ));
    cases.push(variant(
        "indexes/person_all_all",
        "copyright",
        person_all_index::build_person_all_all_context(std::slice::from_ref(&person_all_c))?,
    ));

    // The pagers: a page in the middle and the last page of each paged list.
    for (name, pagination) in [("middle-page", MIDDLE), ("last-page", LAST)] {
        let mut works = work_index.clone();
        works.pagination = pagination.clone();
        cases.push(variant(
            "indexes/works",
            name,
            work_index::build_work_index_context(&works)?,
        ));

        let mut wip = wip_work.clone();
        wip.pagination = pagination.clone();
        cases.push(variant(
            "indexes/wip_works",
            name,
            wip_work_index::build_wip_work_index_context(&wip)?,
        ));

        let mut inp = list_inp_data.clone();
        inp.pagination = pagination.clone();
        cases.push(variant(
            "indexes/list_inp",
            name,
            list_inp::build_list_inp_context(&inp)?,
        ));

        let mut index = whatsnew_index.clone();
        index.pagination = pagination.clone();
        // On the last page, an entry of the day before the fixed today: it is marked as recent.
        if name == "last-page" {
            index.entries[0].started_on = Some("2024-06-14".to_string());
        }
        cases.push(variant(
            "whatsnew/index",
            name,
            whatsnew::build_whatsnew_index_context(&index, &today(), &year_links)?,
        ));

        let mut year = whatsnew_year.clone();
        year.pagination = pagination;
        cases.push(variant(
            "whatsnew/year",
            name,
            whatsnew::build_whatsnew_year_context(&year, &today())?,
        ));
    }

    // The top page with the part edited in shinonome (a Natsuzora fragment, output as HTML).
    let mut top_edited = top_data.clone();
    top_edited.editable_content =
        Some("<p>お知らせ：公開中の作品は {[ works_count ]} 点です。</p>\n".to_string());
    let edited_html = top::render_editable_content(&top_edited, today().year())?
        .context("the fixture's editable content is not empty")?;
    cases.push(variant(
        "top/index",
        "editable-content",
        top::build_top_context(&top_edited, &edited_html, today().year())?,
    ));

    Ok(cases)
}

fn golden_path(name: &str) -> PathBuf {
    manifest("tests/golden").join(format!("{}.html", name.replace('/', "__")))
}

#[test]
fn pages_match_their_snapshots() -> Result<()> {
    let registry = TemplateRegistry::load(&manifest("../../templates"))?;
    let mut failures = Vec::new();

    for case in cases()? {
        let html = registry
            .render(case.template, &case.ctx)
            .with_context(|| format!("rendering {}", case.name))?;
        let path = golden_path(&case.name);
        failures.extend(check_golden(
            &case.name,
            &path,
            &html,
            "UPDATE_GOLDEN=1 cargo test snapshots",
        ));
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
    let covered: BTreeSet<String> = cases()?.iter().map(|c| c.template.to_string()).collect();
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

/// Every block of every template, partials included, is rendered by some case.
///
/// The templates are copied with a marker written after each `{[#if]}`, `{[#unless]}`,
/// `{[#each]}` and `{[#else]}`; a marker that is in no page belongs to a block that no
/// case renders, so a mistake in it would pass the snapshots. Add a variant to `cases`.
#[test]
fn every_block_is_rendered_by_a_case() -> Result<()> {
    let block = regex::Regex::new(r"\{\[-?\s*#(?:if|unless|each|else)\b[^\]]*\]\}")?;
    let dir = manifest("../../templates");
    let marked = tempfile::TempDir::new()?;
    // (marker, where the block is)
    let mut blocks: Vec<(String, String)> = Vec::new();
    for path in super::find_files_with_ext(&dir, "ntzr")? {
        let rel = path.strip_prefix(&dir)?;
        let source = std::fs::read_to_string(&path)?;
        let mut out = String::with_capacity(source.len());
        let mut copied = 0;
        for tag in block.find_iter(&source) {
            let marker = format!("ZQ{}QZ", blocks.len());
            let line = source[..tag.start()].matches('\n').count() + 1;
            blocks.push((
                marker.clone(),
                format!("{}:{line} {}", rel.display(), tag.as_str()),
            ));
            out.push_str(&source[copied..tag.end()]);
            out.push_str(&marker);
            copied = tag.end();
        }
        out.push_str(&source[copied..]);
        let to = marked.path().join(rel);
        std::fs::create_dir_all(to.parent().context("a template has a parent directory")?)?;
        std::fs::write(to, out)?;
    }
    assert!(!blocks.is_empty(), "no block was found in the templates");

    let registry = TemplateRegistry::load(marked.path())?;
    let mut pages = String::new();
    for case in cases()? {
        pages.push_str(
            &registry
                .render(case.template, &case.ctx)
                .with_context(|| format!("rendering {} with the markers", case.name))?,
        );
    }
    let missing: Vec<&str> = blocks
        .iter()
        .filter(|(marker, _)| !pages.contains(marker.as_str()))
        .map(|(_, at)| at.as_str())
        .collect();
    assert!(
        missing.is_empty(),
        "{} of {} blocks are rendered by no case (add a variant to `cases`):\n{}",
        missing.len(),
        blocks.len(),
        missing.join("\n")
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

    for case in cases()? {
        let Some(contract) = contracts.get(case.template) else {
            failures.push(format!("{}: no contract", case.name));
            continue;
        };
        if let Err(e) = natsuzora_contract::validate(contract, &case.ctx) {
            failures.push(format!("{}: {e}", case.name));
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
    let covered: BTreeSet<&str> = cases()?.iter().map(|c| c.template).collect();
    let missing: Vec<&String> = contracts
        .names()
        .filter(|name| !covered.contains(name.as_str()))
        .collect();
    assert!(missing.is_empty(), "contracts without a case: {missing:?}");
    Ok(())
}

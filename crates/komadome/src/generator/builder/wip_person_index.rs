use anyhow::Result;
use serde::Serialize;
use serde_json::Value;

use super::{ColumnNav, KanaAnchor, Section, build_column_nav, build_kana_all};
use crate::data::models::{WipPersonIndexData, WipPersonItem};

/// A person of a 作業中 作家リスト page.
#[derive(Serialize)]
struct Person<'a> {
    id: i64,
    name: &'a str,
    unpublished_count: i64,
    copyright_flag: bool,
}

impl<'a> From<&'a WipPersonItem> for Person<'a> {
    fn from(p: &'a WipPersonItem) -> Self {
        Person {
            id: p.id,
            name: &p.name,
            unpublished_count: p.unpublished_count,
            copyright_flag: p.copyright_flag,
        }
    }
}

/// The data of a per-column page (`contracts/indexes/wip_people.ntzc`).
#[derive(Serialize)]
struct WipPersonIndexContext<'a> {
    page_title: String,
    bgcolor: &'static str,
    kana_column: &'a str,
    column_display: &'a str,
    sections: Vec<Section<'a, Person<'a>>>,
    column_nav: Vec<ColumnNav>,
}

/// The data of the consolidated page (`contracts/indexes/person_inp_all_consolidated.ntzc`).
#[derive(Serialize)]
struct WipPersonConsolidatedContext<'a> {
    page_title: &'static str,
    bgcolor: &'static str,
    kana_all: Vec<KanaAnchor<'a>>,
    sections: Vec<Section<'a, Person<'a>>>,
    column_nav: Vec<ColumnNav>,
}

pub fn build_wip_person_index_context(data: &WipPersonIndexData) -> Result<Value> {
    // For "zz" column (empty column_display), Rails renders no sections on per-column page.
    // The sections data is still used by the consolidated page builder.
    let sections = if data.column_display.is_empty() {
        vec![]
    } else {
        data.sections
            .iter()
            .map(|s| Section {
                kana_char: &s.kana_char,
                section_index: s.section_index,
                people: s.people.iter().map(Person::from).collect(),
            })
            .collect()
    };

    Ok(serde_json::to_value(WipPersonIndexContext {
        page_title: format!("作業中　作家リスト：{}行 | 青空文庫", data.column_display),
        bgcolor: crate::tailwind::bgcolor::DEFAULT,
        kana_column: &data.kana_column,
        column_display: &data.column_display,
        sections,
        column_nav: build_column_nav(Some(&data.kana_column)),
    })?)
}

pub fn wip_person_index_filename(kana_column: &str) -> String {
    format!("person_inp_{kana_column}.html")
}

/// Build context for the consolidated person_inp_all.html page (all columns merged)
pub fn build_wip_person_consolidated_context(all_data: &[WipPersonIndexData]) -> Result<Value> {
    // Merge all sections from all columns, re-indexing section_index
    let all_sections: Vec<_> = all_data
        .iter()
        .flat_map(|data| &data.sections)
        .enumerate()
        .map(|(i, s)| Section {
            kana_char: &s.kana_char,
            section_index: i + 1,
            people: s.people.iter().map(Person::from).collect(),
        })
        .collect();

    Ok(serde_json::to_value(WipPersonConsolidatedContext {
        page_title: "作業中　作家リスト：全て | 青空文庫",
        bgcolor: crate::tailwind::bgcolor::DEFAULT,
        kana_all: build_kana_all(&all_sections),
        sections: all_sections,
        column_nav: build_column_nav(None),
    })?)
}

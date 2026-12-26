use anyhow::Result;
use serde::Serialize;
use serde_json::Value;

use super::shown_note;
use crate::data::models::{PersonPageData, PersonWorkInfo};
use crate::generator::kana::Kana;
use crate::generator::site_paths;

/// The data of a person page (`contracts/people/show.ntzc`).
#[derive(Serialize)]
struct PersonContext<'a> {
    page_title: String,
    bgcolor: &'static str,
    person_id: i64,
    last_name: &'a str,
    first_name: &'a str,
    full_name: String,
    full_name_kana: String,
    last_name_kana: &'a str,
    first_name_kana: &'a str,
    name_en: &'a str,
    born_on: &'a str,
    died_on: &'a str,
    copyright_flag: bool,
    description: &'a str,
    kana: &'static str,
    kana_fragment: String,
    other_base_people: Vec<OtherBasePerson<'a>>,
    works: Vec<Work<'a>>,
    has_unpublished_works: bool,
    unpublished_works: Vec<Work<'a>>,
    sites: Vec<Site<'a>>,
}

#[derive(Serialize)]
struct OtherBasePerson<'a> {
    id: i64,
    name: &'a str,
}

/// A published or unpublished work; both are listed the same way.
#[derive(Serialize)]
struct Work<'a> {
    id: i64,
    title: &'a str,
    title_kana: &'a str,
    subtitle: &'a str,
    role: &'a str,
    role_id: i64,
    kana_type: &'a str,
    card_person_id: String,
    work_people: Vec<WorkPerson<'a>>,
}

#[derive(Serialize)]
struct WorkPerson<'a> {
    person_id: i64,
    name: &'a str,
    role_name: &'a str,
}

#[derive(Serialize)]
struct Site<'a> {
    name: &'a str,
    url: &'a str,
    note: &'a str,
}

/// A work of the page. A published work links to its card, so it must have an author
/// (`card_dir` fails without one); an unpublished work has no card page and no link.
fn work(w: &PersonWorkInfo, published: bool) -> Result<Work<'_>> {
    Ok(Work {
        id: w.id,
        title: &w.title,
        title_kana: w.title_kana.as_deref().unwrap_or(""),
        subtitle: w.subtitle.as_deref().unwrap_or(""),
        role: w.role.as_deref().unwrap_or(""),
        role_id: w.role_id,
        kana_type: w.kana_type.as_deref().unwrap_or(""),
        card_person_id: if published {
            site_paths::card_dir(w.id, w.card_person_id)?
        } else {
            String::new()
        },
        work_people: w
            .work_people
            .iter()
            .map(|wp| WorkPerson {
                person_id: wp.person_id,
                name: &wp.name,
                role_name: wp.role_name.as_deref().unwrap_or(""),
            })
            .collect(),
    })
}

/// Build person page context
pub fn build_person_context(data: &PersonPageData) -> Result<Value> {
    let person = &data.person;
    let full_name = person.full_name();

    let bgcolor = if person.copyright_flag {
        crate::tailwind::bgcolor::COPYRIGHT
    } else {
        crate::tailwind::bgcolor::DEFAULT
    };

    // Calculate kana and kana_fragment from sortkey
    let sortkey = person.sortkey.as_deref().unwrap_or("");
    let first_char = sortkey
        .chars()
        .next()
        .map(|c| c.to_string())
        .unwrap_or_default();
    let kana_obj = Kana::from_kana(&first_char);
    let (column_symbol, index_in_column) = kana_obj.to_symbol_and_index();

    Ok(serde_json::to_value(PersonContext {
        page_title: format!("作家別作品リスト：{} | 青空文庫", full_name),
        bgcolor,
        person_id: person.id,
        last_name: &person.last_name,
        first_name: person.first_name.as_deref().unwrap_or(""),
        full_name,
        // "姓読み 名読み"; only the space is left when the person has neither, and the row is left out.
        full_name_kana: person.full_name_kana().trim().to_string(),
        last_name_kana: &person.last_name_kana,
        first_name_kana: person.first_name_kana.as_deref().unwrap_or(""),
        name_en: person.name_en.as_deref().unwrap_or(""),
        born_on: person.born_on.as_deref().unwrap_or(""),
        died_on: person.died_on.as_deref().unwrap_or(""),
        copyright_flag: person.copyright_flag,
        description: person.description.as_deref().unwrap_or(""),
        kana: column_symbol,
        kana_fragment: format!("sec{}", index_in_column + 1),
        other_base_people: data
            .other_base_people
            .iter()
            .map(|p| OtherBasePerson {
                id: p.id,
                name: &p.name,
            })
            .collect(),
        works: data
            .works
            .iter()
            .map(|w| work(w, true))
            .collect::<Result<_>>()?,
        has_unpublished_works: !data.unpublished_works.is_empty(),
        unpublished_works: data
            .unpublished_works
            .iter()
            .map(|w| work(w, false))
            .collect::<Result<_>>()?,
        sites: data
            .sites
            .iter()
            .map(|s| Site {
                name: s.name.as_deref().unwrap_or(""),
                url: s.url.as_deref().unwrap_or(""),
                note: shown_note(&s.note),
            })
            .collect(),
    })?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn person_context_matches_contract() {
        let fixture_path = format!(
            "{}/tests/fixtures/person_page_data.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let data: PersonPageData =
            serde_json::from_str(&std::fs::read_to_string(&fixture_path).unwrap()).unwrap();

        let ctx = build_person_context(&data).unwrap();

        let contract_source = include_str!("../../../../../contracts/people/show.ntzc");
        let contract = natsuzora_contract::parse(contract_source).unwrap();
        natsuzora_contract::validate(&contract, &ctx).unwrap();
    }
}

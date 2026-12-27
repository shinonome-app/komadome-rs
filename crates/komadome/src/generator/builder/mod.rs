pub mod card;
pub mod list_inp;
pub mod pagination;
pub mod person;
pub mod person_all_index;
pub mod person_index;
pub mod soramoyou;
pub mod static_pages;
pub mod text;
pub mod top;
pub mod whatsnew;
pub mod wip_person_index;
pub mod wip_work_index;
pub mod work_index;

use serde::Serialize;

use crate::data::models::WipWorkDetails;
use crate::generator::kana::{COLUMN_CHARS, column_display};

/// One kana column of the footer navigation of the 作家リスト pages.
#[derive(Serialize)]
pub struct ColumnNav {
    column: &'static str,
    display: &'static str,
    /// Absent (not null) on the consolidated pages, which have no current column.
    #[serde(skip_serializing_if = "Option::is_none")]
    is_current: Option<bool>,
}

/// Build the kana column footer navigation shared by the 作家リスト pages.
///
/// Pass `Some(column)` to mark the current column with `is_current`; pass `None`
/// for the consolidated pages that have no single "current" column.
pub fn build_column_nav(current: Option<&str>) -> Vec<ColumnNav> {
    COLUMN_CHARS
        .iter()
        .map(|(col, _)| ColumnNav {
            column: col,
            display: column_display(col),
            is_current: current.map(|cur| *col == cur),
        })
        .collect()
}

/// A section of a 作家リスト page: the people under one kana character.
/// `P` is the page's person entry, which differs by page.
#[derive(Serialize)]
pub struct Section<'a, P> {
    pub kana_char: &'a str,
    pub section_index: usize,
    pub people: Vec<P>,
}

/// A public note (備考) as a page shows it: without the white space around it, and empty when it
/// has nothing else. A template leaves the 備考 row out for an empty note; the related sites of
/// the page of a person keep the row, as the published site does.
pub fn shown_note(note: &Option<String>) -> &str {
    note.as_deref().map(str::trim).unwrap_or("")
}

/// The names of a text that has one name on a line, for a template to show each on its own line.
pub fn names(text: &Option<String>) -> Vec<&str> {
    text.as_deref()
        .map(|text| text.lines().filter(|name| !name.is_empty()).collect())
        .unwrap_or_default()
}

/// What the work-in-progress pages show about a work (`WipWorkDetails`), as the templates read it:
/// a missing value is an empty string. Shared by the 作業中 作品一覧 and the 作家別 作品一覧.
#[derive(Serialize)]
pub struct WipWorkDetailsView<'a> {
    non_author_names: Vec<&'a str>,
    inputer_text: &'a str,
    proofreader_text: &'a str,
    work_status_name: &'a str,
    started_on: &'a str,
    teihon_title: &'a str,
    teihon_publisher: &'a str,
    teihon_input_edition: &'a str,
}

impl<'a> From<&'a WipWorkDetails> for WipWorkDetailsView<'a> {
    fn from(d: &'a WipWorkDetails) -> Self {
        let text = |v: &'a Option<String>| v.as_deref().unwrap_or("");
        WipWorkDetailsView {
            non_author_names: names(&d.translator_text),
            inputer_text: text(&d.inputer_text),
            proofreader_text: text(&d.proofreader_text),
            work_status_name: text(&d.work_status_name),
            started_on: text(&d.started_on),
            teihon_title: text(&d.teihon_title),
            teihon_publisher: text(&d.teihon_publisher),
            teihon_input_edition: text(&d.teihon_input_edition),
        }
    }
}

/// An entry of the kana anchor list (`kana_all`) that links to a section.
#[derive(Serialize)]
pub struct KanaAnchor<'a> {
    pub char: &'a str,
    pub section_index: usize,
}

/// Build the kana anchor list (`kana_all`) from already-built sections.
pub fn build_kana_all<'a, P>(sections: &[Section<'a, P>]) -> Vec<KanaAnchor<'a>> {
    sections
        .iter()
        .map(|s| KanaAnchor {
            char: s.kana_char,
            section_index: s.section_index,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A published work that is linked to its card must have an author, on every page that links it.
    /// The URL is not guessed (`/cards//card1.html`, `/cards/000000/...`): the page fails, naming the work.
    #[test]
    fn a_work_without_an_author_fails_every_page_that_links_its_card() {
        use crate::data::models::PersonPageData;
        use serde::de::DeserializeOwned;
        use serde_json::Value;

        fn fixture<T: DeserializeOwned>(name: &str, remove: &[&str]) -> T {
            let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
            let mut value: Value =
                serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
            for pointer in remove {
                *value.pointer_mut(pointer).unwrap() = Value::Null;
            }
            serde_json::from_value(value).unwrap()
        }
        fn fails<T>(result: anyhow::Result<T>, page: &str) {
            let err = result
                .err()
                .unwrap_or_else(|| panic!("{page} should fail"))
                .to_string();
            assert!(err.contains("has no author"), "{page}: {err}");
        }

        let today = crate::dates::ymd(2024, 6, 15);
        let whatsnew = fixture("whatsnew_data.json", &["/entries/0/card_person_id"]);
        fails(
            whatsnew::build_whatsnew_index_context(&whatsnew, &today, &[]),
            "whatsnew index",
        );
        fails(
            whatsnew::build_whatsnew_year_context(&whatsnew, &today),
            "whatsnew year",
        );

        let top = fixture("top_page_data.json", &["/new_works/0/card_person_id"]);
        fails(top::build_top_context(&top, "", 2024), "top");

        let works = fixture(
            "work_index_data.json",
            &["/works/0/card_person_id", "/works/0/person_id"],
        );
        fails(work_index::build_work_index_context(&works), "work index");

        // The person page links the card of a published work only.
        let published: PersonPageData =
            fixture("person_page_data.json", &["/works/0/card_person_id"]);
        fails(person::build_person_context(&published), "person page");
        let mut unpublished = published;
        unpublished.unpublished_works = std::mem::take(&mut unpublished.works);
        assert!(person::build_person_context(&unpublished).is_ok());
    }
}

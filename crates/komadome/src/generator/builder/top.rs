use anyhow::Result;
use serde::Serialize;
use serde_json::Value;

use crate::data::models::TopPageData;
use crate::generator::site_paths;

/// The data of the top page (`contracts/top/index.ntzc`).
#[derive(Serialize)]
struct TopContext<'a> {
    page_title: &'static str,
    bgcolor: &'static str,
    new_works: Vec<NewWork<'a>>,
    new_works_published_on: &'a str,
    latest_news_published_on: &'a str,
    topics: Vec<Topic<'a>>,
    works_count: i64,
    works_copyright_count: i64,
    works_noncopyright_count: i64,
    editable_content_html: &'a str,
}

#[derive(Serialize)]
struct NewWork<'a> {
    work_id: i64,
    title: &'a str,
    subtitle: &'a str,
    author_text: &'a str,
    card_person_dir: String,
}

#[derive(Serialize)]
struct Topic<'a> {
    id: i64,
    /// The file name of the page the entry is on (`site_paths::soramoyou_page_filename`).
    page: String,
    anchor: String,
    title: &'a str,
    published_on: &'a str,
    year: i32,
}

/// Build context for the top page (index.html). `editable_content_html` is the page's editable
/// fragment, already rendered (`render_editable_content`), or empty. `current_year` is the year
/// of the build date: it decides which page a topic links to.
pub fn build_top_context(
    data: &TopPageData,
    editable_content_html: &str,
    current_year: i32,
) -> Result<Value> {
    let ctx = TopContext {
        page_title: "青空文庫",
        bgcolor: crate::tailwind::bgcolor::WHITE,
        new_works: data
            .new_works
            .iter()
            .map(|w| {
                Ok(NewWork {
                    work_id: w.work_id,
                    title: &w.title,
                    subtitle: w.subtitle.as_deref().unwrap_or(""),
                    author_text: w.author_text.as_deref().unwrap_or(""),
                    card_person_dir: site_paths::card_dir(w.work_id, w.card_person_id)?,
                })
            })
            .collect::<Result<_>>()?,
        new_works_published_on: data.new_works_published_on.as_deref().unwrap_or(""),
        latest_news_published_on: data.latest_news_published_on.as_deref().unwrap_or(""),
        topics: data
            .topics
            .iter()
            .map(|t| {
                let year = t.year.unwrap_or(0);
                Topic {
                    id: t.id,
                    page: site_paths::soramoyou_page_filename(year, current_year),
                    anchor: site_paths::news_anchor(t.id),
                    title: &t.title,
                    published_on: t.published_on.as_deref().unwrap_or(""),
                    year,
                }
            })
            .collect(),
        works_count: data.works_count,
        works_copyright_count: data.works_copyright_count,
        works_noncopyright_count: data.works_noncopyright_count,
        editable_content_html,
    };

    Ok(serde_json::to_value(ctx)?)
}

/// Renders the natsuzora fragment edited in the shinonome admin, with the page's own context
/// (without the fragment) as its data. `None` if there is no fragment.
///
/// The fragment is parsed without `Partials`, so `{[!include]}` is disabled, as in shinonome's
/// EditableContentRenderer. It is data edited by people: an error here is to be reported by the
/// caller, who decides what the page shows instead.
pub fn render_editable_content(data: &TopPageData, current_year: i32) -> Result<Option<String>> {
    let Some(src) = data
        .editable_content
        .as_deref()
        .filter(|s| !s.trim().is_empty())
    else {
        return Ok(None);
    };
    let base = build_top_context(data, "", current_year)?;
    let html = natsuzora::Template::parse(src)?.render(&base)?;
    Ok(Some(html))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture_data() -> TopPageData {
        let fixture_path = format!(
            "{}/tests/fixtures/top_page_data.json",
            env!("CARGO_MANIFEST_DIR")
        );
        serde_json::from_str(&std::fs::read_to_string(&fixture_path).unwrap()).unwrap()
    }

    /// The year of the build in these tests: the fixture's topic is of 2024.
    const YEAR: i32 = 2024;

    fn validate_contract(ctx: &Value) {
        let contract_source = include_str!("../../../../../contracts/top/index.ntzc");
        let contract = natsuzora_contract::parse(contract_source).unwrap();
        natsuzora_contract::validate(&contract, ctx).unwrap();
    }

    #[test]
    fn top_context_matches_contract() {
        let ctx = build_top_context(&fixture_data(), "", YEAR).unwrap();
        validate_contract(&ctx);
    }

    #[test]
    fn renders_editable_content_fragment() {
        let mut data = fixture_data();
        data.editable_content = Some("<p>total: {[ works_count ]}</p>".to_string());

        let html = render_editable_content(&data, YEAR).unwrap().unwrap();
        assert_eq!(html, format!("<p>total: {}</p>", data.works_count));

        let ctx = build_top_context(&data, &html, YEAR).unwrap();
        assert_eq!(ctx["editable_content_html"], Value::String(html));
        validate_contract(&ctx);
    }

    /// The link to a topic, as the default body (templates/top/_body.ntzr) and the seed of the
    /// editable content write it: the page the entry is on, and its anchor on that page.
    const TOPIC_LINKS: &str =
        "{[#each topics as topic]}/soramoyou/{[ topic.page ]}#{[ topic.anchor ]}{[/each]}";

    /// As on the published site: the news of the current year are on the index page.
    #[test]
    fn a_topic_of_the_current_year_links_to_the_index_page() {
        let mut data = fixture_data();
        data.editable_content = Some(TOPIC_LINKS.to_string());

        let html = render_editable_content(&data, 2024).unwrap().unwrap();
        assert_eq!(html, "/soramoyou/soramoyouindex.html#000001");
    }

    #[test]
    fn a_topic_of_a_past_year_links_to_the_page_of_its_year() {
        let mut data = fixture_data();
        data.editable_content = Some(TOPIC_LINKS.to_string());

        let html = render_editable_content(&data, 2025).unwrap().unwrap();
        assert_eq!(html, "/soramoyou/soramoyou2024.html#000001");
    }

    /// An editable content written before `topic.page` existed keeps working.
    #[test]
    fn a_fragment_can_still_name_the_page_by_the_year() {
        let mut data = fixture_data();
        data.editable_content = Some(
            "{[#each topics as topic]}/soramoyou/soramoyou{[ topic.year ]}.html#{[ topic.anchor ]}{[/each]}"
                .to_string(),
        );

        let html = render_editable_content(&data, YEAR).unwrap().unwrap();
        assert_eq!(html, "/soramoyou/soramoyou2024.html#000001");
    }

    #[test]
    fn there_is_no_fragment_when_it_is_missing_or_blank() {
        let mut data = fixture_data();
        for editable in [None, Some(String::new()), Some(" \n".to_string())] {
            data.editable_content = editable;
            assert_eq!(render_editable_content(&data, YEAR).unwrap(), None);
        }
    }

    #[test]
    fn an_invalid_fragment_is_an_error_for_the_caller_to_report() {
        let mut data = fixture_data();
        data.editable_content = Some("{[#if".to_string());
        assert!(render_editable_content(&data, YEAR).is_err());
    }

    #[test]
    fn a_fragment_cannot_include_a_partial() {
        let mut data = fixture_data();
        data.editable_content = Some("{[!include /top/body]}".to_string());
        assert!(render_editable_content(&data, YEAR).is_err());
    }
}

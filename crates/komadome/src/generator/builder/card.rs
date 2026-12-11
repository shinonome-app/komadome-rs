use std::sync::LazyLock;

use anyhow::Result;
use regex::Regex;
use serde::Serialize;
use serde_json::Value;

use crate::data::masters::Masters;
use crate::data::models::{CardData, PersonRef, WorkfileInfo};
use crate::generator::builder::nl2br;

/// Old `link.js` script tags to strip from note fields.
static LINK_JS_SCRIPT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(<br\s*/?>)?<div id=?"?link"?></div><script[^>]*src="[^"]*link\.js"[^>]*></script>"#,
    )
    .expect("the link.js pattern is a valid regex")
});

/// The data of a 図書カード page (`contracts/cards/show.ntzc`).
#[derive(Serialize)]
struct CardContext<'a> {
    page_title: String,
    bgcolor: &'static str,
    work_id: i64,
    person_id: i64,
    first_author_id: i64,
    title: &'a str,
    booklog_url: String,
    voyger_url: String,
    airzoshi_url: String,
    rodoku_url: String,
    title_kana: &'a str,
    subtitle: &'a str,
    subtitle_kana: &'a str,
    original_title: &'a str,
    collection: &'a str,
    collection_kana: &'a str,
    kana_type: &'a str,
    started_on: &'a str,
    note: String,
    first_appearance: &'a str,
    description: String,
    has_copyright: bool,
    card_path: String,
    /// null when the work has no XHTML file.
    xhtml_url: Option<String>,
    bibclasses_text: String,
    authors: Vec<Author<'a>>,
    translators: Vec<Contributor<'a>>,
    editors: Vec<Contributor<'a>>,
    workfiles: Vec<Workfile<'a>>,
    original_books: Vec<OriginalBook<'a>>,
    work_workers: Vec<WorkWorker<'a>>,
    bibclasses: Vec<Bibclass<'a>>,
    work_people_details: Vec<WorkPersonDetail<'a>>,
    sites: Vec<Site<'a>>,
}

#[derive(Serialize)]
struct Author<'a> {
    id: i64,
    name: &'a str,
    name_kana: &'a str,
    copyright_flag: bool,
}

/// A translator or an editor.
#[derive(Serialize)]
struct Contributor<'a> {
    id: i64,
    name: &'a str,
    name_kana: &'a str,
}

impl<'a> From<&'a PersonRef> for Contributor<'a> {
    fn from(p: &'a PersonRef) -> Self {
        Contributor {
            id: p.id,
            name: &p.name,
            name_kana: &p.name_kana,
        }
    }
}

#[derive(Serialize)]
struct Workfile<'a> {
    id: i64,
    filename: &'a str,
    filesize: Option<i32>,
    filetype: &'a str,
    filetype_id: i64,
    is_html: bool,
    compresstype: &'a str,
    charset: &'a str,
    file_encoding: &'a str,
    url: &'a str,
    download_url: String,
    download_display: String,
    registered_on: &'a str,
    last_updated_on: &'a str,
}

impl<'a> From<&'a WorkfileInfo> for Workfile<'a> {
    fn from(f: &'a WorkfileInfo) -> Self {
        Workfile {
            id: f.id,
            filename: f.filename.as_deref().unwrap_or(""),
            filesize: f.filesize,
            filetype: f.filetype.as_deref().unwrap_or(""),
            filetype_id: f.filetype_id,
            is_html: f.is_html,
            compresstype: f.compresstype.as_deref().unwrap_or(""),
            charset: f.charset.as_deref().unwrap_or(""),
            file_encoding: f.file_encoding.as_deref().unwrap_or(""),
            url: f.url.as_deref().unwrap_or(""),
            download_url: workfile_download_url(f),
            download_display: workfile_download_display(f),
            registered_on: f.registered_on.as_deref().unwrap_or(""),
            last_updated_on: f.last_updated_on.as_deref().unwrap_or(""),
        }
    }
}

#[derive(Serialize)]
struct OriginalBook<'a> {
    is_first: bool,
    title: &'a str,
    publisher: &'a str,
    first_pubdate: &'a str,
    input_edition: &'a str,
    proof_edition: &'a str,
    booktype: &'a str,
    booktype_id: Option<i64>,
}

#[derive(Serialize)]
struct WorkWorker<'a> {
    name: &'a str,
    role: &'a str,
}

#[derive(Serialize)]
struct Bibclass<'a> {
    name: &'a str,
    num: &'a str,
    note: &'a str,
}

#[derive(Serialize)]
struct WorkPersonDetail<'a> {
    index: usize,
    is_first: bool,
    role_name: &'a str,
    person_id: i64,
    name: &'a str,
    name_kana: &'a str,
    name_en: &'a str,
    born_on: &'a str,
    died_on: &'a str,
    description: String,
}

#[derive(Serialize)]
struct Site<'a> {
    name: &'a str,
    url: &'a str,
}

/// Build card page context from card data
pub fn build_card_context(
    card: &CardData,
    _masters: &Masters,
    main_site_url: &str,
) -> Result<Value> {
    let bgcolor = if card.has_copyright() {
        crate::tailwind::bgcolor::COPYRIGHT
    } else {
        crate::tailwind::bgcolor::DEFAULT
    };

    // First author ID for header nav link
    let first_author_id = card.authors.first().map(|a| a.id).unwrap_or(card.person_id);

    // Find XHTML workfile URL for "いますぐ XHTML 版で読む" link
    let xhtml_url = card
        .workfiles
        .iter()
        .find(|f| f.is_html)
        .and_then(|f| workfile_top_xhtml_url(f, first_author_id, main_site_url));

    // Format bibclasses as comma-separated string
    let bibclasses_text = card
        .bibclasses
        .iter()
        .map(|b| match b.note.as_deref() {
            Some(note) if !note.is_empty() => format!("{}{} {}", b.name, b.num, note),
            _ => format!("{} {}", b.name, b.num),
        })
        .collect::<Vec<_>>()
        .join(", ");

    // External link URLs for LinkComponent
    let booklog_url = format!("http://booklog.jp/item/7/{}", card.work_id);
    let voyger_url = format!(
        "http://aozora.binb.jp/reader/main.html?cid={}",
        card.work_id
    );
    let airzoshi_url = format!(
        "https://www.satokazzz.com/airzoshi/reader.php?action=aozora&id={}",
        card.work_id
    );
    let rodoku_url = format!(
        "https://www.google.co.jp/search?hl=ja&source=hp&q=青空文庫+朗読+{}",
        card.title
    );

    Ok(serde_json::to_value(CardContext {
        page_title: format!("図書カード：{} | 青空文庫", card.title),
        bgcolor,
        work_id: card.work_id,
        person_id: card.person_id,
        first_author_id,
        title: &card.title,
        booklog_url,
        voyger_url,
        airzoshi_url,
        rodoku_url,
        title_kana: card.title_kana.as_deref().unwrap_or(""),
        subtitle: card.subtitle.as_deref().unwrap_or(""),
        subtitle_kana: card.subtitle_kana.as_deref().unwrap_or(""),
        original_title: card.original_title.as_deref().unwrap_or(""),
        collection: card.collection.as_deref().unwrap_or(""),
        collection_kana: card.collection_kana.as_deref().unwrap_or(""),
        kana_type: card.kana_type.as_deref().unwrap_or(""),
        started_on: card.started_on.as_deref().unwrap_or(""),
        note: card
            .note
            .as_ref()
            .map(|n| cleanup_note(n))
            .unwrap_or_default(),
        first_appearance: card.first_appearance.as_deref().unwrap_or(""),
        description: card.description.as_deref().map(nl2br).unwrap_or_default(),
        has_copyright: card.has_copyright(),
        card_path: super::card_relative_path(card.person_id, card.work_id),
        xhtml_url,
        bibclasses_text,
        authors: card
            .authors
            .iter()
            .map(|a| Author {
                id: a.id,
                name: &a.name,
                name_kana: &a.name_kana,
                copyright_flag: a.copyright_flag,
            })
            .collect(),
        translators: card.translators.iter().map(Contributor::from).collect(),
        editors: card.editors.iter().map(Contributor::from).collect(),
        workfiles: card.workfiles.iter().map(Workfile::from).collect(),
        original_books: card
            .original_books
            .iter()
            .enumerate()
            .map(|(i, b)| OriginalBook {
                is_first: i == 0,
                title: &b.title,
                publisher: b.publisher.as_deref().unwrap_or(""),
                first_pubdate: b.first_pubdate.as_deref().unwrap_or(""),
                input_edition: b.input_edition.as_deref().unwrap_or(""),
                proof_edition: b.proof_edition.as_deref().unwrap_or(""),
                booktype: b.booktype.as_deref().unwrap_or(""),
                booktype_id: b.booktype_id,
            })
            .collect(),
        work_workers: card
            .work_workers
            .iter()
            .map(|w| WorkWorker {
                name: w.name.as_deref().unwrap_or(""),
                role: w.role.as_deref().unwrap_or(""),
            })
            .collect(),
        bibclasses: card
            .bibclasses
            .iter()
            .map(|b| Bibclass {
                name: &b.name,
                num: &b.num,
                note: b.note.as_deref().unwrap_or(""),
            })
            .collect(),
        work_people_details: card
            .work_people_details
            .iter()
            .enumerate()
            .map(|(i, wp)| WorkPersonDetail {
                index: i,
                is_first: i == 0,
                role_name: &wp.role_name,
                person_id: wp.person_id,
                name: &wp.name,
                name_kana: &wp.name_kana,
                name_en: wp.name_en.as_deref().unwrap_or(""),
                born_on: wp.born_on.as_deref().unwrap_or(""),
                died_on: wp.died_on.as_deref().unwrap_or(""),
                description: wp.description.as_deref().map(nl2br).unwrap_or_default(),
            })
            .collect(),
        sites: card
            .sites
            .iter()
            .map(|s| Site {
                name: s.name.as_deref().unwrap_or(""),
                url: s.url.as_deref().unwrap_or(""),
            })
            .collect(),
    })?)
}

/// Clean up note field (remove old link.js references, etc.)
pub fn cleanup_note(note: &str) -> String {
    LINK_JS_SCRIPT_RE.replace_all(note, "").to_string()
}

/// Build the href for the top "いますぐ XHTML 版で読む" link.
/// Ruby Workfile#download_url に合わせ、`{main_site_url}{download_path}` の絶対 URL。
fn workfile_top_xhtml_url(f: &WorkfileInfo, person_id: i64, main_site_url: &str) -> Option<String> {
    if let Some(url) = f.url.as_deref() {
        if !url.is_empty() {
            return Some(url.to_string());
        }
    }
    f.filename
        .as_deref()
        .map(|fname| format!("{main_site_url}/cards/{person_id:06}/files/{fname}"))
}

/// Build the href for the download table link.
/// Ruby template の `./files/{filename}` (page-relative path) と同じ形。
fn workfile_download_url(f: &WorkfileInfo) -> String {
    if let Some(url) = f.url.as_deref() {
        if !url.is_empty() {
            return url.to_string();
        }
    }
    match f.filename.as_deref() {
        Some(fname) => format!("./files/{fname}"),
        None => String::new(),
    }
}

/// Build the display text for the download table link.
/// Ruby template と同じ: url 指定があればそれ、無ければ filename のみ。
fn workfile_download_display(f: &WorkfileInfo) -> String {
    if let Some(url) = f.url.as_deref() {
        if !url.is_empty() {
            return url.to_string();
        }
    }
    f.filename.as_deref().unwrap_or("").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cleanup_note() {
        // 実データの書式（空 div + script、引用符欠け・相対 src 込み）を丸ごと除去する。
        let note = r#"本文<br><div id=link"></div><script type="text/javascript" src="../link.js"></script>後ろ"#;
        let cleaned = cleanup_note(note);
        assert_eq!(cleaned, "本文後ろ");
    }

    #[test]
    fn description_newlines_become_br() {
        let fixture_path = format!(
            "{}/tests/fixtures/card_data.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let masters_path = format!(
            "{}/tests/fixtures/masters_data.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let mut card: CardData =
            serde_json::from_str(&std::fs::read_to_string(&fixture_path).unwrap()).unwrap();
        let masters = Masters::load(std::path::Path::new(&masters_path)).unwrap();

        card.description = Some("一行目\r\n二行目\n三行目".to_string());
        if let Some(wp) = card.work_people_details.first_mut() {
            wp.description = Some("人物\r\n説明\n行".to_string());
        }
        let ctx = build_card_context(&card, &masters, "https://www.aozora.gr.jp").unwrap();

        assert_eq!(ctx["description"], "一行目<br>二行目<br>三行目");
        assert_eq!(
            ctx["work_people_details"][0]["description"],
            "人物<br>説明<br>行"
        );
    }

    #[test]
    fn card_context_matches_contract() {
        let fixture_path = format!(
            "{}/tests/fixtures/card_data.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let masters_path = format!(
            "{}/tests/fixtures/masters_data.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let card: CardData =
            serde_json::from_str(&std::fs::read_to_string(&fixture_path).unwrap()).unwrap();
        let masters = Masters::load(std::path::Path::new(&masters_path)).unwrap();

        let ctx = build_card_context(&card, &masters, "https://www.aozora.gr.jp").unwrap();

        let contract_source = include_str!("../../../../../contracts/cards/show.ntzc");
        let contract = natsuzora_contract::parse(contract_source).unwrap();
        natsuzora_contract::validate(&contract, &ctx).unwrap();
    }
}

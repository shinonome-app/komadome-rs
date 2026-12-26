use anyhow::Result;
use serde::Serialize;
use serde_json::Value;

use super::shown_note;
use super::text::nl2br;
use crate::data::models::{CardData, PersonRef, WorkfileInfo};
use crate::generator::site_paths;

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
    /// Whether the card has the 備考 row (and the links in it): the work has a note.
    has_note: bool,
    note: &'a str,
    first_appearance: &'a str,
    description: String,
    has_copyright: bool,
    card_path: String,
    /// What a link to the card shows where it is shared (the Open Graph tags of the page).
    og_url: String,
    og_title: String,
    og_image: String,
    /// The "いますぐ…版で読む" links: one for each HTML or XHTML file of the work.
    read_links: Vec<ReadLink>,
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

/// `booktypes.id` of the 底本 (2 is the 底本の親本).
const BOOKTYPE_TEIHON: i64 = 1;

/// The image shown with a shared link to a card: the logo, which the site keeps under `/images/`
/// (the images are put on the server apart from the build).
const OG_IMAGE_PATH: &str = "images/top_logo_300x300.png";

/// The edition used for the input or for the proofreading, as the card shows it: for the 底本
/// only, as on the published site. A 親本 has neither line, also when the data has them.
fn shown_edition(edition: &Option<String>, is_teihon: bool) -> &str {
    if is_teihon {
        edition.as_deref().unwrap_or("")
    } else {
        ""
    }
}

/// A link to read the work in the browser, at the top of the card.
#[derive(Serialize)]
struct ReadLink {
    /// "XHTML" or "HTML", as the published site writes it: by the name of the file type.
    label: &'static str,
    url: String,
}

#[derive(Serialize)]
struct OriginalBook<'a> {
    is_first: bool,
    title: &'a str,
    publisher: &'a str,
    first_pubdate: &'a str,
    input_edition: &'a str,
    proof_edition: &'a str,
    note: &'a str,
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
    note: &'a str,
}

/// Build card page context from card data
pub fn build_card_context(card: &CardData, main_site_url: &str) -> Result<Value> {
    let bgcolor = if card.has_copyright() {
        crate::tailwind::bgcolor::COPYRIGHT
    } else {
        crate::tailwind::bgcolor::DEFAULT
    };

    // First author ID for header nav link. The authors come by person id (the export), and the
    // first author is the first of them (docs/sql.md).
    let first_author_id = card.authors.first().map(|a| a.id).unwrap_or(card.person_id);

    // The links to read the work in the browser: every HTML and XHTML file, in the order of
    // the files (by file type and id, so the HTML ones come first), as on the published site.
    let read_links: Vec<ReadLink> = card
        .workfiles
        .iter()
        .filter(|f| f.is_html)
        .filter_map(|f| {
            let url = workfile_top_xhtml_url(f, first_author_id, main_site_url)?;
            let is_xhtml = f
                .filetype
                .as_deref()
                .is_some_and(|name| name.starts_with('X'));
            Some(ReadLink {
                label: if is_xhtml { "XHTML" } else { "HTML" },
                url,
            })
        })
        .collect();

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

    // The title of the card where a link to it is shared: the title and the authors, as the
    // published site writes it ("吾輩は猫である (夏目 漱石)", the authors joined by a wide space).
    let author_names: Vec<&str> = card.authors.iter().map(|a| a.name.as_str()).collect();
    let og_title = format!("{} ({})", card.title, author_names.join("\u{3000}"));
    let card_path = site_paths::card_relative_path(card.person_id, card.work_id);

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
        has_note: card.note.is_some(),
        note: card.note.as_deref().unwrap_or(""),
        first_appearance: card.first_appearance.as_deref().unwrap_or(""),
        description: card.description.as_deref().map(nl2br).unwrap_or_default(),
        has_copyright: card.has_copyright(),
        og_url: format!("{main_site_url}/{card_path}"),
        og_title,
        og_image: format!("{main_site_url}/{OG_IMAGE_PATH}"),
        card_path,
        read_links,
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
            .map(|(i, b)| {
                let is_teihon = b.booktype_id == Some(BOOKTYPE_TEIHON);
                OriginalBook {
                    is_first: i == 0,
                    title: &b.title,
                    publisher: b.publisher.as_deref().unwrap_or(""),
                    first_pubdate: b.first_pubdate.as_deref().unwrap_or(""),
                    input_edition: shown_edition(&b.input_edition, is_teihon),
                    proof_edition: shown_edition(&b.proof_edition, is_teihon),
                    // 底本にも親本にも出す (現行サイトと同じ)。
                    note: shown_note(&b.note),
                    booktype: b.booktype.as_deref().unwrap_or(""),
                    booktype_id: b.booktype_id,
                }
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
                // "姓読み 名読み"; only the space is left when the person has neither.
                name_kana: wp.name_kana.trim(),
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
                note: shown_note(&s.note),
            })
            .collect(),
    })?)
}

/// Build the href for the top "いますぐ XHTML 版で読む" link.
/// Ruby Workfile#download_url に合わせ、`{main_site_url}{download_path}` の絶対 URL。
fn workfile_top_xhtml_url(f: &WorkfileInfo, person_id: i64, main_site_url: &str) -> Option<String> {
    if let Some(url) = f.url.as_deref()
        && !url.is_empty()
    {
        return Some(url.to_string());
    }
    f.filename
        .as_deref()
        .map(|fname| format!("{main_site_url}/cards/{person_id:06}/files/{fname}"))
}

/// Build the href for the download table link.
/// Ruby template の `./files/{filename}` (page-relative path) と同じ形。
fn workfile_download_url(f: &WorkfileInfo) -> String {
    if let Some(url) = f.url.as_deref()
        && !url.is_empty()
    {
        return url.to_string();
    }
    match f.filename.as_deref() {
        Some(fname) => format!("./files/{fname}"),
        None => String::new(),
    }
}

/// Build the display text for the download table link.
/// Ruby template と同じ: url 指定があればそれ、無ければ filename のみ。
fn workfile_download_display(f: &WorkfileInfo) -> String {
    if let Some(url) = f.url.as_deref()
        && !url.is_empty()
    {
        return url.to_string();
    }
    f.filename.as_deref().unwrap_or("").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn description_newlines_become_br() {
        let fixture_path = format!(
            "{}/tests/fixtures/card_data.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let mut card: CardData =
            serde_json::from_str(&std::fs::read_to_string(&fixture_path).unwrap()).unwrap();

        card.description = Some("一行目\r\n二行目\n三行目".to_string());
        if let Some(wp) = card.work_people_details.first_mut() {
            wp.description = Some("人物\r\n説明\n行".to_string());
        }
        let ctx = build_card_context(&card, "https://www.aozora.gr.jp").unwrap();

        assert_eq!(ctx["description"], "一行目<br>二行目<br>三行目");
        assert_eq!(
            ctx["work_people_details"][0]["description"],
            "人物<br>説明<br>行"
        );
    }

    /// One link for each HTML or XHTML file, labelled by its type, in the order of the files.
    #[test]
    fn there_is_a_read_link_for_each_html_and_xhtml_file() {
        let fixture_path = format!(
            "{}/tests/fixtures/card_data.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let mut card: CardData =
            serde_json::from_str(&std::fs::read_to_string(&fixture_path).unwrap()).unwrap();
        let file = |filetype: &str, filename: &str, is_html: bool| {
            let mut f = card.workfiles[0].clone();
            f.filetype = Some(filetype.to_string());
            f.filename = Some(filename.to_string());
            f.url = None;
            f.is_html = is_html;
            f
        };
        card.workfiles = vec![
            file("テキストファイル(ルビあり)", "1_ruby.zip", false),
            file("HTMLファイル", "1.html", true),
            file("XHTMLファイル", "1_100.html", true),
        ];
        let person = card.authors[0].id;

        let ctx = build_card_context(&card, "https://www.aozora.gr.jp").unwrap();

        assert_eq!(
            ctx["read_links"],
            serde_json::json!([
                { "label": "HTML", "url": format!("https://www.aozora.gr.jp/cards/{person:06}/files/1.html") },
                { "label": "XHTML", "url": format!("https://www.aozora.gr.jp/cards/{person:06}/files/1_100.html") },
            ])
        );

        card.workfiles.truncate(1);
        let ctx = build_card_context(&card, "https://www.aozora.gr.jp").unwrap();
        assert_eq!(ctx["read_links"], serde_json::json!([]));
    }

    #[test]
    fn the_editions_are_shown_for_the_teihon_only() {
        let fixture_path = format!(
            "{}/tests/fixtures/card_data.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let mut card: CardData =
            serde_json::from_str(&std::fs::read_to_string(&fixture_path).unwrap()).unwrap();
        let book = |booktype_id| {
            let mut b = card.original_books[0].clone();
            b.booktype_id = Some(booktype_id);
            b.input_edition = Some("初版".to_string());
            b.proof_edition = Some("第2刷".to_string());
            b
        };
        card.original_books = vec![book(1), book(2)];

        let ctx = build_card_context(&card, "https://www.aozora.gr.jp").unwrap();

        assert_eq!(ctx["original_books"][0]["input_edition"], "初版");
        assert_eq!(ctx["original_books"][0]["proof_edition"], "第2刷");
        assert_eq!(ctx["original_books"][1]["input_edition"], "");
        assert_eq!(ctx["original_books"][1]["proof_edition"], "");
    }

    /// A work without a note has no 備考 row; one whose note was only the link.js tag has the
    /// row, empty but for the links.
    #[test]
    fn the_note_row_is_there_when_the_work_has_a_note() {
        let fixture_path = format!(
            "{}/tests/fixtures/card_data.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let mut card: CardData =
            serde_json::from_str(&std::fs::read_to_string(&fixture_path).unwrap()).unwrap();
        let has_note = |card: &CardData| {
            build_card_context(card, "https://www.aozora.gr.jp").unwrap()["has_note"].clone()
        };

        assert_eq!(has_note(&card), true);
        card.note = Some(String::new());
        assert_eq!(has_note(&card), true);
        card.note = None;
        assert_eq!(has_note(&card), false);
    }

    /// What a shared link to the card shows: its URL on the site, the title with the authors, and
    /// the logo.
    #[test]
    fn the_open_graph_values_are_the_url_the_title_with_the_authors_and_the_logo() {
        let fixture_path = format!(
            "{}/tests/fixtures/card_data.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let mut card: CardData =
            serde_json::from_str(&std::fs::read_to_string(&fixture_path).unwrap()).unwrap();
        card.work_id = 50768;
        card.person_id = 50;
        card.title = "麻を刈る".to_string();
        let mut second = card.authors[0].clone();
        card.authors[0].name = "泉 鏡花".to_string();
        second.name = "泉 鏡太郎".to_string();
        card.authors.push(second);

        let ctx = build_card_context(&card, "https://www.aozora.gr.jp").unwrap();

        assert_eq!(
            ctx["og_url"],
            "https://www.aozora.gr.jp/cards/000050/card50768.html"
        );
        assert_eq!(ctx["og_title"], "麻を刈る (泉 鏡花\u{3000}泉 鏡太郎)");
        assert_eq!(
            ctx["og_image"],
            "https://www.aozora.gr.jp/images/top_logo_300x300.png"
        );
    }

    #[test]
    fn card_context_matches_contract() {
        let fixture_path = format!(
            "{}/tests/fixtures/card_data.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let card: CardData =
            serde_json::from_str(&std::fs::read_to_string(&fixture_path).unwrap()).unwrap();

        let ctx = build_card_context(&card, "https://www.aozora.gr.jp").unwrap();

        let contract_source = include_str!("../../../../../contracts/cards/show.ntzc");
        let contract = natsuzora_contract::parse(contract_source).unwrap();
        natsuzora_contract::validate(&contract, &ctx).unwrap();
    }
}

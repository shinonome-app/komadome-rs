//! `list_person_all_extended.zip` / `list_person_all_extended_utf8.zip` の生成。
//!
//! 現行サイト (www.aozora.gr.jp) の CSV と同じ書き方にする。その CSV を作っている旧システム
//! (makeinpcsv.php) の規則:
//!   - 行は、公開中の作品と、その作品に関わる人物 (役割を問わない) の組ごと。人物の読み、作品の読みの順。
//!   - 55 列。公開日と最終更新日だけは引用符で囲まず、ほかの列は空でも囲む。
//!   - 作品 ID、人物 ID は 6 桁にゼロで埋める。
//!   - テキストと XHTML/HTML のファイルは、ファイル種別の順に見て選ぶ ([`pick_files`])。

use anyhow::Result;
use serde_json::Value;
use sqlx::PgPool;
use std::path::Path;
use time::{Date, PrimitiveDateTime};

use super::{Field, headers, id6, push_line, write_header, write_pair};
use crate::generator::site_paths;

/// CSV に書く URL (図書カード、ファイル) の先頭。現行サイトの CSV と同じく、www.aozora.gr.jp で固定する。
/// 設定の `main_site_url` (どのサイトとしてページを作るか) には従わない: CSV は配られて外で使われるデータで、
/// 作品の URL は、どのサイトで作っても同じでなければならない。
const SITE_URL: &str = "https://www.aozora.gr.jp";

struct Row {
    work_id: i64,
    title: String,
    title_kana: Option<String>,
    work_sortkey: Option<String>,
    subtitle: Option<String>,
    subtitle_kana: Option<String>,
    original_title: Option<String>,
    first_appearance: Option<String>,
    bibclass_label: Option<String>,
    kana_type_name: Option<String>,
    work_copyright_flag: bool,
    started_on: Option<Date>,
    work_updated_at: Option<PrimitiveDateTime>,
    first_author_id: Option<i64>,

    person_id: i64,
    last_name: Option<String>,
    first_name: Option<String>,
    last_name_kana: Option<String>,
    first_name_kana: Option<String>,
    person_sortkey: Option<String>,
    person_sortkey2: Option<String>,
    last_name_en: Option<String>,
    first_name_en: Option<String>,

    role_name: Option<String>,
    born_on: Option<String>,
    died_on: Option<String>,
    person_copyright_flag: bool,

    teihon_json: Option<Value>,
    oyahon_json: Option<Value>,

    inputer_text: Option<String>,
    proofreader_text: Option<String>,

    files_json: Option<Value>,
}

pub async fn generate(pool: &PgPool, zip_dir: &Path, today: Date) -> Result<()> {
    println!("[finished_extended] querying...");
    let rows: Vec<Row> =
        sqlx::query_file_as!(Row, "queries/generate_zip/finished_extended.sql", today)
            .fetch_all(pool)
            .await?;

    println!("  -> {} rows", rows.len());

    let mut buf = Vec::with_capacity(rows.len() * 1000);
    write_header(&mut buf, headers::FINISHED_EXTENDED)?;
    for r in &rows {
        write_row(&mut buf, r);
    }

    write_pair(zip_dir, "list_person_all_extended", &buf, today)?;
    Ok(())
}

/// NULL の列は、空の値として書く。
fn q(value: &Option<String>) -> &str {
    value.as_deref().unwrap_or("")
}

fn flag(value: bool) -> &'static str {
    if value { "あり" } else { "なし" }
}

fn write_row(buf: &mut Vec<u8>, r: &Row) {
    let work_id = id6(r.work_id);
    let started_on = r.started_on.map(crate::dates::iso).unwrap_or_default();
    // Rails 設定が `default_timezone = :local`、`time_zone = 'Asia/Tokyo'` のため、
    // TIMESTAMP カラムは JST で保存・読み出される。PrimitiveDateTime をそのまま整形すれば JST。
    let work_updated_at = r
        .work_updated_at
        .map(|at| crate::dates::iso(at.date()))
        .unwrap_or_default();
    let card_url = r
        .first_author_id
        .map(|aid| {
            format!(
                "{SITE_URL}/{}",
                site_paths::card_relative_path(aid, r.work_id)
            )
        })
        .unwrap_or_default();
    let person_id = id6(r.person_id);

    let teihon = r.teihon_json.as_ref().and_then(|v| v.as_array());
    let oyahon = r.oyahon_json.as_ref().and_then(|v| v.as_array());
    // 底本/親本は最大2冊ぶんを列展開する。
    // (親本には input_edition/proof_edition がなく、その2フィールドは空のまま使わない)
    let teihon0 = BookCols::from_json(teihon, 0);
    let teihon1 = BookCols::from_json(teihon, 1);
    let oyahon0 = BookCols::from_json(oyahon, 0);
    let oyahon1 = BookCols::from_json(oyahon, 1);

    let files: Vec<FileCols> = r
        .files_json
        .as_ref()
        .and_then(|v| v.as_array())
        .map(|files| {
            files
                .iter()
                .map(|f| FileCols::from_json(f, r.work_id, r.first_author_id))
                .collect()
        })
        .unwrap_or_default();
    let (text, html) = pick_files(&files);
    let empty = FileCols::default();
    let text = text.unwrap_or(&empty);
    let html = html.unwrap_or(&empty);

    use Field::{Bare, Quoted};
    push_line(
        buf,
        &[
            // 作品 (1-14)
            Quoted(&work_id),
            Quoted(&r.title),
            Quoted(q(&r.title_kana)),
            Quoted(q(&r.work_sortkey)),
            Quoted(q(&r.subtitle)),
            Quoted(q(&r.subtitle_kana)),
            Quoted(q(&r.original_title)),
            Quoted(q(&r.first_appearance)),
            Quoted(q(&r.bibclass_label)),
            Quoted(q(&r.kana_type_name)),
            Quoted(flag(r.work_copyright_flag)),
            Bare(&started_on),
            Bare(&work_updated_at),
            Quoted(&card_url),
            // 人物 (15-23)
            Quoted(&person_id),
            Quoted(q(&r.last_name)),
            Quoted(q(&r.first_name)),
            Quoted(q(&r.last_name_kana)),
            Quoted(q(&r.first_name_kana)),
            Quoted(q(&r.person_sortkey)),
            Quoted(q(&r.person_sortkey2)),
            Quoted(q(&r.last_name_en)),
            Quoted(q(&r.first_name_en)),
            // 役割等 (24-27)
            Quoted(q(&r.role_name)),
            Quoted(q(&r.born_on)),
            Quoted(q(&r.died_on)),
            Quoted(flag(r.person_copyright_flag)),
            // 底本1 + 親本1 (28-35)
            Quoted(&teihon0.title),
            Quoted(&teihon0.publisher),
            Quoted(&teihon0.first_pubdate),
            Quoted(&teihon0.input_edition),
            Quoted(&teihon0.proof_edition),
            Quoted(&oyahon0.title),
            Quoted(&oyahon0.publisher),
            Quoted(&oyahon0.first_pubdate),
            // 底本2 + 親本2 (36-43)
            Quoted(&teihon1.title),
            Quoted(&teihon1.publisher),
            Quoted(&teihon1.first_pubdate),
            Quoted(&teihon1.input_edition),
            Quoted(&teihon1.proof_edition),
            Quoted(&oyahon1.title),
            Quoted(&oyahon1.publisher),
            Quoted(&oyahon1.first_pubdate),
            // 入力者・校正者 (44-45)
            Quoted(q(&r.inputer_text)),
            Quoted(q(&r.proofreader_text)),
            // テキストファイル (46-50)
            Quoted(&text.url),
            Quoted(&text.last_updated_on),
            Quoted(&text.encoding),
            Quoted(&text.charset),
            Quoted(&text.revision_count),
            // XHTML/HTMLファイル (51-55)
            Quoted(&html.url),
            Quoted(&html.last_updated_on),
            Quoted(&html.encoding),
            Quoted(&html.charset),
            Quoted(&html.revision_count),
        ],
    );
}

/// 底本/親本1冊ぶんの CSV 列。json_agg 配列の `idx` 番目要素から取り出す。
/// 親本には input_edition/proof_edition が無く、その場合は空文字のままになる。
struct BookCols {
    title: String,
    publisher: String,
    first_pubdate: String,
    input_edition: String,
    proof_edition: String,
}

impl BookCols {
    fn from_json(arr: Option<&Vec<Value>>, idx: usize) -> Self {
        let book = arr.and_then(|a| a.get(idx));
        BookCols {
            title: json_str(book, "title"),
            publisher: json_str(book, "publisher"),
            first_pubdate: json_str(book, "first_pubdate"),
            input_edition: json_str(book, "input_edition"),
            proof_edition: json_str(book, "proof_edition"),
        }
    }
}

/// JSON の値から文字列フィールドを取り出す。なければ空文字。
fn json_str(value: Option<&Value>, key: &str) -> String {
    value
        .and_then(|v| v.get(key))
        .and_then(|v| v.as_str())
        .map(String::from)
        .unwrap_or_default()
}

/// ファイル 1 つぶんの CSV 列と、選ぶのに使うファイル種別の名前。
#[derive(Default)]
struct FileCols {
    filetype_name: String,
    url: String,
    last_updated_on: String,
    encoding: String,
    charset: String,
    revision_count: String,
}

impl FileCols {
    fn from_json(file: &Value, work_id: i64, first_author_id: Option<i64>) -> Self {
        let file = Some(file);
        let text = |key: &str| {
            file.and_then(|f| f.get(key))
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
        };
        // A file registered long ago has no name stored; it is published under the name the
        // site derives for it (site_paths::workfile_name), as on the card.
        let filename = site_paths::workfile_name(
            work_id,
            text("filename"),
            text("filetype_extension"),
            text("compresstype_extension"),
        );
        FileCols {
            filetype_name: json_str(file, "filetype_name"),
            url: build_download_url(text("url"), filename.as_deref(), first_author_id),
            last_updated_on: json_str(file, "last_updated_on"),
            encoding: json_str(file, "encoding"),
            charset: json_str(file, "charset"),
            revision_count: file
                .and_then(|f| f.get("revision_count"))
                .and_then(|v| v.as_i64())
                .map(|n| n.to_string())
                .unwrap_or_default(),
        }
    }
}

/// テキストの列と、XHTML/HTML の列に出すファイルを選ぶ。旧システムと同じ手順:
/// ファイル種別の順に見ていき、
///   - 種別の名前に「テキスト」を含む最初のファイルを、テキストの列に出す。
///   - XHTML/HTML の列には、最初の「XHTML」のファイルを出す。それより前にある「HTML」のファイルは、
///     XHTML が見つかるまでの仮のもので、あとの HTML、XHTML に置き換わる。
///
/// 2 つ目以降のテキストのファイルは、HTML の候補としても扱わない。両方が決まったら、そこでやめる。
fn pick_files(files: &[FileCols]) -> (Option<&FileCols>, Option<&FileCols>) {
    let mut text = None;
    let mut html = None;
    let mut html_is_xhtml = false;
    for file in files {
        if text.is_some() && html_is_xhtml {
            break;
        }
        let name = file.filetype_name.as_str();
        if name.contains("テキスト") && text.is_none() {
            text = Some(file);
        } else if html_is_xhtml {
            // XHTML が決まったあとは、XHTML/HTML の列を変えない
        } else if name.contains("XHTML") {
            html = Some(file);
            html_is_xhtml = true;
        } else if name.contains("HTML") {
            html = Some(file);
        }
    }
    (text, html)
}

/// ファイルの URL。外部のファイル (url のあるもの) はその url、なければ
/// `https://www.aozora.gr.jp/cards/{author_id:06}/files/{filename}`。
fn build_download_url(url: Option<&str>, filename: Option<&str>, author_id: Option<i64>) -> String {
    if let Some(u) = url
        && !u.is_empty()
    {
        return u.to_string();
    }
    match (filename, author_id) {
        (Some(fname), Some(aid)) if !fname.is_empty() => {
            format!("{SITE_URL}/cards/{aid:06}/files/{fname}")
        }
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(filetype_name: &str, url: &str) -> FileCols {
        FileCols {
            filetype_name: filetype_name.to_string(),
            url: url.to_string(),
            ..FileCols::default()
        }
    }

    fn picked(files: &[FileCols]) -> (&str, &str) {
        let (text, html) = pick_files(files);
        (
            text.map_or("", |f| f.url.as_str()),
            html.map_or("", |f| f.url.as_str()),
        )
    }

    #[test]
    fn the_first_text_file_and_the_first_xhtml_file_are_picked() {
        let files = [
            file("テキストファイル(ルビあり)", "ruby.zip"),
            file("テキストファイル(ルビなし)", "txt.zip"),
            file("HTMLファイル", "old.html"),
            file("エキスパンドブックファイル", "a.ebk"),
            file("XHTMLファイル", "new.html"),
        ];
        assert_eq!(picked(&files), ("ruby.zip", "new.html"));
    }

    #[test]
    fn an_html_file_is_shown_when_there_is_no_xhtml_file() {
        let files = [
            file("テキストファイル(ルビなし)", "txt.zip"),
            file("HTMLファイル", "first.html"),
            file("HTMLファイル", "second.html"),
        ];
        // a later HTML file replaces an earlier one, as in the old system
        assert_eq!(picked(&files), ("txt.zip", "second.html"));
    }

    #[test]
    fn the_url_of_a_file_is_on_the_published_site_whatever_the_configuration() {
        assert_eq!(
            build_download_url(None, Some("59898_ruby_70679.zip"), Some(1257)),
            "https://www.aozora.gr.jp/cards/001257/files/59898_ruby_70679.zip"
        );
        // a file kept elsewhere has its own URL
        assert_eq!(
            build_download_url(
                Some("http://example.com/a.html"),
                Some("x.html"),
                Some(1257)
            ),
            "http://example.com/a.html"
        );
        assert_eq!(build_download_url(None, None, Some(1257)), "");
        assert_eq!(build_download_url(None, Some("x.html"), None), "");
    }

    #[test]
    fn a_file_of_another_kind_is_in_neither_column() {
        let files = [
            file("入力完了ファイル", "done.zip"),
            file("PDFファイル", "a.pdf"),
        ];
        assert_eq!(picked(&files), ("", ""));
        assert_eq!(picked(&[]), ("", ""));
    }
}

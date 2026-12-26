//! `list_person_all_extended.zip` / `list_person_all_extended_utf8.zip` の生成。
//!
//! Ruby `CsvCreator#write_extended` (csv_creator.rb:111-186) と同じ 55 列の構成を再現する。
//! 公開作品 (`work_status_id = 1 AND started_on <= today`) を `(work, work_person)` 単位で展開
//! (同じ人物でも別 role なら 2 行)。

use anyhow::Result;
use serde_json::Value;
use sqlx::PgPool;
use std::path::Path;
use time::{Date, PrimitiveDateTime};

use super::{headers, make_csv_writer, write_header, write_pair};
use crate::generator::site_paths;

/// 図書カード URL は本番 aozora.gr.jp で固定 (Ruby `Work#card_url` 参照)。
/// Workfile のダウンロード URL とは違って config の MAIN_SITE_URL に依存しない。
const CARD_BASE_URL: &str = "https://www.aozora.gr.jp";

struct Row {
    work_id: i64,
    title: String,
    title_kana: Option<String>,
    work_sortkey: Option<String>,
    subtitle: Option<String>,
    subtitle_kana: Option<String>,
    original_title: Option<String>,
    first_appearance: Option<String>,
    bibclasses_num: Option<String>,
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

    text_url: Option<String>,
    text_filename: Option<String>,
    text_filetype_extension: Option<String>,
    text_compresstype_extension: Option<String>,
    text_updated_at: Option<PrimitiveDateTime>,
    text_revision_count: Option<i32>,
    text_encoding_name: Option<String>,
    text_charset_name: Option<String>,

    html_url: Option<String>,
    html_filename: Option<String>,
    html_filetype_extension: Option<String>,
    html_compresstype_extension: Option<String>,
    html_updated_at: Option<PrimitiveDateTime>,
    html_revision_count: Option<i32>,
    html_encoding_name: Option<String>,
    html_charset_name: Option<String>,
}

pub async fn generate(
    pool: &PgPool,
    zip_dir: &Path,
    today: Date,
    main_site_url: &str,
) -> Result<()> {
    println!("[finished_extended] querying...");
    let rows: Vec<Row> =
        sqlx::query_file_as!(Row, "queries/generate_zip/finished_extended.sql", today)
            .fetch_all(pool)
            .await?;

    println!("  -> {} rows", rows.len());

    let mut buf = Vec::with_capacity(rows.len() * 1000);
    write_header(&mut buf, headers::FINISHED_EXTENDED)?;
    {
        let mut w = make_csv_writer(&mut buf);
        for r in &rows {
            write_row(&mut w, r, main_site_url)?;
        }
        w.flush()?;
    }

    write_pair(zip_dir, "list_person_all_extended", &buf)?;
    Ok(())
}

fn write_row(w: &mut csv::Writer<&mut Vec<u8>>, r: &Row, main_site_url: &str) -> Result<()> {
    let work_copyright = if r.work_copyright_flag {
        "あり"
    } else {
        "なし"
    };
    let person_copyright = if r.person_copyright_flag {
        "あり"
    } else {
        "なし"
    };

    let work_id = r.work_id.to_string();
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
                "{CARD_BASE_URL}/{}",
                site_paths::card_relative_path(aid, r.work_id)
            )
        })
        .unwrap_or_default();

    let person_id = r.person_id.to_string();
    let born_on = r.born_on.as_deref().unwrap_or("");
    let died_on = r.died_on.as_deref().unwrap_or("");

    let teihon = r.teihon_json.as_ref().and_then(|v| v.as_array());
    let oyahon = r.oyahon_json.as_ref().and_then(|v| v.as_array());

    // 底本/親本は最大2冊ぶんを列展開する。idx 違いの取り出しを値オブジェクトに集約。
    // (親本には input_edition/proof_edition がなく、その2フィールドは空のまま使わない)
    let teihon0 = BookCols::from_json(teihon, 0);
    let teihon1 = BookCols::from_json(teihon, 1);
    let oyahon0 = BookCols::from_json(oyahon, 0);
    let oyahon1 = BookCols::from_json(oyahon, 1);

    // A file registered long ago has no name stored; it is published under the name the
    // site derives for it (site_paths::workfile_name), as on the card.
    let text_filename = site_paths::workfile_name(
        r.work_id,
        r.text_filename.as_deref(),
        r.text_filetype_extension.as_deref(),
        r.text_compresstype_extension.as_deref(),
    );
    let html_filename = site_paths::workfile_name(
        r.work_id,
        r.html_filename.as_deref(),
        r.html_filetype_extension.as_deref(),
        r.html_compresstype_extension.as_deref(),
    );
    // text/html ファイルのダウンロード URL を Workfile#download_url と同形式で構築する。
    let text_dl_url = build_download_url(
        r.text_url.as_deref(),
        text_filename.as_deref(),
        r.first_author_id,
        main_site_url,
    );
    let html_dl_url = build_download_url(
        r.html_url.as_deref(),
        html_filename.as_deref(),
        r.first_author_id,
        main_site_url,
    );

    // Ruby の `text_file&.updated_at` は Rails の Time オブジェクトをそのまま CSV に書く。
    // CSV 出力時の `to_s` は `2024-12-01 12:34:56 +0900` 形式 (JST)。
    // shinonome は `default_timezone = :local` で TIMESTAMP を JST 保存するため変換不要。
    let text_updated_at = format_workfile_timestamp(r.text_updated_at);
    let html_updated_at = format_workfile_timestamp(r.html_updated_at);
    let text_revision = r
        .text_revision_count
        .map(|n| n.to_string())
        .unwrap_or_default();
    let html_revision = r
        .html_revision_count
        .map(|n| n.to_string())
        .unwrap_or_default();

    w.write_record([
        // 作品 (1-14)
        work_id.as_str(),
        r.title.as_str(),
        r.title_kana.as_deref().unwrap_or(""),
        r.work_sortkey.as_deref().unwrap_or(""),
        r.subtitle.as_deref().unwrap_or(""),
        r.subtitle_kana.as_deref().unwrap_or(""),
        r.original_title.as_deref().unwrap_or(""),
        r.first_appearance.as_deref().unwrap_or(""),
        r.bibclasses_num.as_deref().unwrap_or(""),
        r.kana_type_name.as_deref().unwrap_or(""),
        work_copyright,
        started_on.as_str(),
        work_updated_at.as_str(),
        card_url.as_str(),
        // 人物 (15-23)
        person_id.as_str(),
        r.last_name.as_deref().unwrap_or(""),
        r.first_name.as_deref().unwrap_or(""),
        r.last_name_kana.as_deref().unwrap_or(""),
        r.first_name_kana.as_deref().unwrap_or(""),
        r.person_sortkey.as_deref().unwrap_or(""),
        r.person_sortkey2.as_deref().unwrap_or(""),
        r.last_name_en.as_deref().unwrap_or(""),
        r.first_name_en.as_deref().unwrap_or(""),
        // 役割等 (24-27)
        r.role_name.as_deref().unwrap_or(""),
        born_on,
        died_on,
        person_copyright,
        // 底本1 + 親本1 (28-35)
        teihon0.title.as_str(),
        teihon0.publisher.as_str(),
        teihon0.first_pubdate.as_str(),
        teihon0.input_edition.as_str(),
        teihon0.proof_edition.as_str(),
        oyahon0.title.as_str(),
        oyahon0.publisher.as_str(),
        oyahon0.first_pubdate.as_str(),
        // 底本2 + 親本2 (36-43)
        teihon1.title.as_str(),
        teihon1.publisher.as_str(),
        teihon1.first_pubdate.as_str(),
        teihon1.input_edition.as_str(),
        teihon1.proof_edition.as_str(),
        oyahon1.title.as_str(),
        oyahon1.publisher.as_str(),
        oyahon1.first_pubdate.as_str(),
        // 入力者・校正者 (44-45)
        r.inputer_text.as_deref().unwrap_or(""),
        r.proofreader_text.as_deref().unwrap_or(""),
        // テキストファイル (46-50)
        text_dl_url.as_str(),
        text_updated_at.as_str(),
        r.text_encoding_name.as_deref().unwrap_or(""),
        r.text_charset_name.as_deref().unwrap_or(""),
        text_revision.as_str(),
        // HTMLファイル (51-55)
        html_dl_url.as_str(),
        html_updated_at.as_str(),
        r.html_encoding_name.as_deref().unwrap_or(""),
        r.html_charset_name.as_deref().unwrap_or(""),
        html_revision.as_str(),
    ])?;
    Ok(())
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
        BookCols {
            title: json_str(arr, idx, "title"),
            publisher: json_str(arr, idx, "publisher"),
            first_pubdate: json_str(arr, idx, "first_pubdate"),
            input_edition: json_str(arr, idx, "input_edition"),
            proof_edition: json_str(arr, idx, "proof_edition"),
        }
    }
}

/// JSON array の `idx` 番目要素から文字列フィールドを取り出す。なければ空文字。
fn json_str(arr: Option<&Vec<Value>>, idx: usize, key: &str) -> String {
    arr.and_then(|a| a.get(idx))
        .and_then(|v| v.get(key))
        .and_then(|v| v.as_str())
        .map(String::from)
        .unwrap_or_default()
}

/// Workfile#download_url の Rust 版。url が空でなければ url、なければ
/// `{main_site_url}/cards/{author_id:06}/files/{filename}`。
fn build_download_url(
    url: Option<&str>,
    filename: Option<&str>,
    author_id: Option<i64>,
    main_site_url: &str,
) -> String {
    if let Some(u) = url
        && !u.is_empty()
    {
        return u.to_string();
    }
    match (filename, author_id) {
        (Some(fname), Some(aid)) if !fname.is_empty() => {
            format!("{main_site_url}/cards/{aid:06}/files/{fname}")
        }
        _ => String::new(),
    }
}

/// Workfile.updated_at を Ruby の `Time#to_s` (Asia/Tokyo) と同じ
/// `YYYY-MM-DD HH:MM:SS +0900` 形式で書き出す。
///
/// shinonome は `default_timezone = :local` で TIMESTAMP を JST のまま保存しているため、
/// 読み出した PrimitiveDateTime をそのまま整形すれば JST になる。
fn format_workfile_timestamp(ts: Option<PrimitiveDateTime>) -> String {
    let Some(ts) = ts else { return String::new() };
    format!("{} +0900", crate::dates::iso_seconds(ts))
}

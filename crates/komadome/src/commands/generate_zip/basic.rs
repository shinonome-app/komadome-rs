//! 基本版 CSV (`list_inp_person_all*.zip` / `list_person_all*.zip`) の生成。
//!
//! 未公開作品版 (Ruby `CsvCreator#write_inp`, csv_creator.rb:36-71) と
//! 公開作品版 (Ruby `CsvCreator#write_finished`, csv_creator.rb:73-109) は
//! 「対象作品の絞り込み条件」と「校正に使用した版」列の有無以外は同一なので、
//! [`BasicKind`] で切り替える単一実装に統合している。

use anyhow::Result;
use sqlx::PgPool;
use std::path::Path;

use super::{headers, make_csv_writer, write_header, write_pair};

/// 基本版 CSV の種別。未公開作品 (inp) と公開作品 (finished) の差分を表す。
#[derive(Clone, Copy)]
pub enum BasicKind {
    /// 未公開作品基本版 (`list_inp_person_all*.zip`)。
    Inp,
    /// 公開作品基本版 (`list_person_all*.zip`)。「校正に使用した版」列を含む。
    Finished,
}

impl BasicKind {
    fn log_label(self) -> &'static str {
        match self {
            BasicKind::Inp => "inp_basic",
            BasicKind::Finished => "finished_basic",
        }
    }

    fn header(self) -> &'static str {
        match self {
            BasicKind::Inp => headers::INP_BASIC,
            BasicKind::Finished => headers::FINISHED_BASIC,
        }
    }

    fn base_name(self) -> &'static str {
        match self {
            BasicKind::Inp => "list_inp_person_all",
            BasicKind::Finished => "list_person_all",
        }
    }

    /// 公開済みの作品か (false なら作業中の作品)。SQL (`queries/generate_zip/basic.sql`) の述語を選ぶ。
    fn is_finished(self) -> bool {
        matches!(self, BasicKind::Finished)
    }

    /// 「校正に使用した版」列を CSV に出力するか。
    fn include_proof_edition(self) -> bool {
        matches!(self, BasicKind::Finished)
    }
}

#[derive(sqlx::FromRow)]
struct Row {
    person_id: i64,
    person_name: String,
    work_id: i64,
    work_title: String,
    kana_type_name: Option<String>,
    not_author_text: Option<String>,
    inputer_text: Option<String>,
    proofreader_text: Option<String>,
    work_status_name: Option<String>,
    started_on: Option<chrono::NaiveDate>,
    teihon_title: Option<String>,
    teihon_publisher: Option<String>,
    teihon_input_edition: Option<String>,
    teihon_proof_edition: Option<String>,
}

pub async fn generate(
    pool: &PgPool,
    zip_dir: &Path,
    today: chrono::NaiveDate,
    kind: BasicKind,
) -> Result<()> {
    println!("[{}] querying...", kind.log_label());

    // proof_edition は両版とも SELECT する (inp 版では CSV に出さないだけ)。
    // これにより Row と SQL を 1 つに保てる。
    let rows: Vec<Row> = sqlx::query_file_as!(
        Row,
        "queries/generate_zip/basic.sql",
        today,
        kind.is_finished()
    )
    .fetch_all(pool)
    .await?;

    println!("  -> {} rows", rows.len());

    let include_proof = kind.include_proof_edition();
    let mut buf = Vec::with_capacity(rows.len() * 200);
    write_header(&mut buf, kind.header())?;
    {
        let mut w = make_csv_writer(&mut buf);
        for r in &rows {
            let person_id = r.person_id.to_string();
            let work_id = r.work_id.to_string();
            let started_on = r.started_on.map(|d| d.to_string()).unwrap_or_default();
            let mut record = vec![
                person_id.as_str(),
                r.person_name.as_str(),
                work_id.as_str(),
                r.work_title.as_str(),
                r.kana_type_name.as_deref().unwrap_or(""),
                r.not_author_text.as_deref().unwrap_or(""),
                r.inputer_text.as_deref().unwrap_or(""),
                r.proofreader_text.as_deref().unwrap_or(""),
                r.work_status_name.as_deref().unwrap_or(""),
                started_on.as_str(),
                r.teihon_title.as_deref().unwrap_or(""),
                r.teihon_publisher.as_deref().unwrap_or(""),
                r.teihon_input_edition.as_deref().unwrap_or(""),
            ];
            if include_proof {
                record.push(r.teihon_proof_edition.as_deref().unwrap_or(""));
            }
            w.write_record(&record)?;
        }
        w.flush()?;
    }

    write_pair(zip_dir, kind.base_name(), &buf)?;
    Ok(())
}

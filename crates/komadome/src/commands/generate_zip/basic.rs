//! 基本版 CSV (`list_inp_person_all*.zip` / `list_person_all*.zip`) の生成。
//!
//! 現行サイト (www.aozora.gr.jp) の CSV と同じ書き方にする。その CSV を作っている旧システム
//! (makeinpcsv.php) の規則:
//!   - 行は、作品と、その作品に関わる人物 (役割を問わない) の組ごと。人物の読み、作品の読みの順。
//!   - 人物 ID、作品 ID は 6 桁にゼロで埋め、引用符で囲まない。仮名遣い種別、状態、状態の開始日も囲まない。
//!   - 名前、作品名、底本の列は、空でも引用符で囲む。
//!   - 作品名は、副題があれば「作品名 副題」。
//!
//! 未公開作品版と公開作品版は、対象の作品と「校正に使用した版」列の有無だけが違うので、
//! [`BasicKind`] で切り替える。

use anyhow::Result;
use sqlx::PgPool;
use std::path::Path;

use super::{Field, headers, id6, push_line, write_header, write_pair};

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

struct Row {
    person_id: i64,
    person_name: String,
    work_id: i64,
    work_title: String,
    work_subtitle: Option<String>,
    kana_type_name: Option<String>,
    not_author_text: Option<String>,
    inputer_text: Option<String>,
    proofreader_text: Option<String>,
    work_status_name: Option<String>,
    started_on: Option<time::Date>,
    teihon_title: Option<String>,
    teihon_publisher: Option<String>,
    teihon_input_edition: Option<String>,
    teihon_proof_edition: Option<String>,
}

pub async fn generate(
    pool: &PgPool,
    zip_dir: &Path,
    today: time::Date,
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
    for r in &rows {
        let person_id = id6(r.person_id);
        let work_id = id6(r.work_id);
        // 副題があれば「作品名 副題」
        let title = match r.work_subtitle.as_deref() {
            Some(subtitle) if !subtitle.is_empty() => format!("{} {subtitle}", r.work_title),
            _ => r.work_title.clone(),
        };
        let started_on = r.started_on.map(crate::dates::iso).unwrap_or_default();
        let mut record = vec![
            Field::Bare(&person_id),
            Field::Quoted(&r.person_name),
            Field::Bare(&work_id),
            Field::Quoted(&title),
            Field::Bare(r.kana_type_name.as_deref().unwrap_or("")),
            Field::Quoted(r.not_author_text.as_deref().unwrap_or("")),
            Field::Quoted(r.inputer_text.as_deref().unwrap_or("")),
            Field::Quoted(r.proofreader_text.as_deref().unwrap_or("")),
            Field::Bare(r.work_status_name.as_deref().unwrap_or("")),
            Field::Bare(&started_on),
            Field::Quoted(r.teihon_title.as_deref().unwrap_or("")),
            Field::Quoted(r.teihon_publisher.as_deref().unwrap_or("")),
            Field::Quoted(r.teihon_input_edition.as_deref().unwrap_or("")),
        ];
        if include_proof {
            record.push(Field::Quoted(
                r.teihon_proof_edition.as_deref().unwrap_or(""),
            ));
        }
        push_line(&mut buf, &record);
    }

    write_pair(zip_dir, kind.base_name(), &buf, today)?;
    Ok(())
}

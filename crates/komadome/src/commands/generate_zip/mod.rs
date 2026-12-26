//! `generate-zip` サブコマンド: 作品と人物の一覧の CSV を zip にして作る。
//!
//! 公開作品 (基本/拡充)・未公開作品 (基本) の 3 系統 × SJIS/UTF-8 の合計 6 個の zip
//! を `assets.zip_dir` (デフォルト `data/csv_zip/`) に生成する。
//!
//! 中身は、現行サイト (www.aozora.gr.jp) が配っている CSV と同じ書き方にする。その CSV を作っている
//! 旧システム (makeinpcsv.php) の規則に合わせてある: 行の単位と並び、列ごとの引用符の有無、ID の桁、
//! Shift_JIS への変換。現行と合わせられないのは、旧システムが順序を決めていないところだけ
//! (読みが同じ作品どうしの順、底本やファイルが複数あるときにどれを先に出すか)。
//! ファイル名規約は本番 aozora.gr.jp 準拠:
//!   - list_person_all.zip / list_person_all_utf8.zip
//!   - list_person_all_extended.zip / list_person_all_extended_utf8.zip
//!   - list_inp_person_all.zip / list_inp_person_all_utf8.zip

mod basic;
mod finished_extended;
mod headers;

use anyhow::{Context, Result};
use std::fs;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

use sqlx::PgPool;

use crate::commands::export::db;
use crate::config::Config;

/// UTF-8 BOM を CSV 先頭に付加する際に使うバイト列。
const UTF8_BOM: &[u8] = b"\xEF\xBB\xBF";

/// `generate-zip` のエントリーポイント。
pub async fn run(config: &Config) -> Result<()> {
    let start = Instant::now();

    let zip_dir = resolve_zip_dir(config)?;
    fs::create_dir_all(&zip_dir)
        .with_context(|| format!("Failed to create zip dir: {}", zip_dir.display()))?;

    println!("Generating CSV zip files in {}...\n", zip_dir.display());

    let pool = db::connect(config).await?;
    let today = crate::clock::build_date();

    generate_all(&pool, &zip_dir, today, &config.output.main_site_url).await?;

    pool.close().await;

    let elapsed = start.elapsed();
    println!("\nGenerated 6 zip files in {:.2}s", elapsed.as_secs_f64());
    Ok(())
}

/// 3 系統 (公開作品の基本版、公開作品の拡充版、未公開作品の基本版) の zip を作る。
async fn generate_all(
    pool: &PgPool,
    zip_dir: &Path,
    today: time::Date,
    main_site_url: &str,
) -> Result<()> {
    basic::generate(pool, zip_dir, today, basic::BasicKind::Finished).await?;
    finished_extended::generate(pool, zip_dir, today, main_site_url).await?;
    basic::generate(pool, zip_dir, today, basic::BasicKind::Inp).await?;
    Ok(())
}

/// `[assets] zip_dir` 設定を取得する。設定がなければエラー。
fn resolve_zip_dir(config: &Config) -> Result<PathBuf> {
    config
        .assets
        .as_ref()
        .and_then(|a| a.zip_dir.clone())
        .context("`[assets] zip_dir` must be configured to generate zip files")
}

/// 生成した CSV を SJIS と UTF-8 の 2 種類で zip 化して書き出す。
///
/// `base_name` は zip ファイル名のベース (例: `list_person_all`)。
/// 拡張子なしで渡す。
/// `csv_body_utf8` は BOM 付き UTF-8 の CSV バイト列。
pub(super) fn write_pair(
    zip_dir: &Path,
    base_name: &str,
    csv_body_utf8: &[u8],
    today: time::Date,
) -> Result<()> {
    // UTF-8 zip
    let utf8_zip_path = zip_dir.join(format!("{base_name}_utf8.zip"));
    let utf8_csv_name = format!("{base_name}_utf8.csv");
    write_zip(&utf8_zip_path, &utf8_csv_name, csv_body_utf8, today)
        .with_context(|| format!("Failed to write {}", utf8_zip_path.display()))?;

    // SJIS zip: UTF-8 (BOM 付) を CP932 にエンコードし直す。BOM は SJIS では除去。
    let csv_body_sjis = encode_sjis(csv_body_utf8)?;
    let sjis_zip_path = zip_dir.join(format!("{base_name}.zip"));
    let sjis_csv_name = format!("{base_name}.csv");
    write_zip(&sjis_zip_path, &sjis_csv_name, &csv_body_sjis, today)
        .with_context(|| format!("Failed to write {}", sjis_zip_path.display()))?;

    println!(
        "  -> {} ({} bytes), {} ({} bytes)",
        utf8_zip_path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy(),
        csv_body_utf8.len(),
        sjis_zip_path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy(),
        csv_body_sjis.len(),
    );
    Ok(())
}

/// JIS X 0208 の文字のうち、Unicode への対応が JIS の表と CP932 の表で違うもの: (JIS の表の文字, CP932 の表の文字)。
/// `encoding_rs` は CP932 の表なので、左の文字を Shift_JIS にできない。現行サイトの CSV は、左の文字も同じ
/// 符号 (「—」は 0x815C、「〜」は 0x8160) に変換しているので、変換の前に右の文字に置き換える。
/// DB にあるのは「—」と「〜」。ほかは同じ扱いにしてある。
const JIS_TO_CP932: &[(char, char)] = &[
    ('\u{2014}', '\u{2015}'), // — EM DASH -> ― HORIZONTAL BAR (0x815C)
    ('\u{301C}', '\u{FF5E}'), // 〜 WAVE DASH -> ～ FULLWIDTH TILDE (0x8160)
    ('\u{2016}', '\u{2225}'), // ‖ -> ∥ (0x8161)
    ('\u{2212}', '\u{FF0D}'), // − MINUS SIGN -> － (0x817C)
    ('\u{00A2}', '\u{FFE0}'), // ¢ -> ￠ (0x8191)
    ('\u{00A3}', '\u{FFE1}'), // £ -> ￡ (0x8192)
    ('\u{00AC}', '\u{FFE2}'), // ¬ -> ￢ (0x81CA)
];

/// UTF-8 の CSV (BOM 付) を Shift_JIS に変換する。BOM は除去する。
/// Shift_JIS にない文字は、現行サイトの CSV と同じく、数値文字参照 (`&#233;`) にする。
fn encode_sjis(utf8_with_bom: &[u8]) -> Result<Vec<u8>> {
    let stripped: &[u8] = utf8_with_bom
        .strip_prefix(UTF8_BOM)
        .unwrap_or(utf8_with_bom);

    let utf8_str = std::str::from_utf8(stripped)
        .context("CSV body is not valid UTF-8 (this is a programming error)")?;
    let utf8_str: String = utf8_str
        .chars()
        .map(|c| {
            JIS_TO_CP932
                .iter()
                .find(|(jis, _)| *jis == c)
                .map_or(c, |(_, cp932)| *cp932)
        })
        .collect();

    let (cow, _, had_unmappable) = encoding_rs::SHIFT_JIS.encode(&utf8_str);
    if had_unmappable {
        // Shift_JIS にない文字は、`encoding_rs` が数値文字参照 (`&#NNNN;`) に置き換える。
        // 現行サイトの CSV も同じ書き方なので、そのまま出す (何件あるかは知らせる)。
        eprintln!(
            "  note: characters that Shift_JIS does not have are written as numeric \
             character references, as on the published site"
        );
    }
    Ok(cow.into_owned())
}

/// 単一 CSV を含む zip を作成する。zip の中の CSV の日付は、基準日 (0 時) にする。
/// 指定しないと 1980-01-01 になり、展開したファイルの日付がおかしく見える。実行時刻にはしない (同じ日の
/// 同じデータからは、同じ zip ができるようにする)。
fn write_zip(
    zip_path: &Path,
    csv_filename: &str,
    csv_body: &[u8],
    today: time::Date,
) -> Result<()> {
    let modified = u16::try_from(today.year())
        .ok()
        .and_then(|year| {
            zip::DateTime::from_date_and_time(year, u8::from(today.month()), today.day(), 0, 0, 0)
                .ok()
        })
        .unwrap_or_default();
    let mut buf = Cursor::new(Vec::new());
    {
        let mut writer = zip::ZipWriter::new(&mut buf);
        let options: zip::write::SimpleFileOptions = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .last_modified_time(modified);
        writer.start_file(csv_filename, options)?;
        writer.write_all(csv_body)?;
        writer.finish()?;
    }
    fs::write(zip_path, buf.into_inner())?;
    Ok(())
}

/// CSV の 1 つの値。現行サイトの CSV (旧システム) は、列ごとに、引用符で囲むかどうかが決まっている。
pub(super) enum Field<'a> {
    /// `"…"` で囲む。値の中の `"` は `""` にする。空でも `""` と書く。
    Quoted(&'a str),
    /// そのまま書く (ID、日付、種別の名前など、記号を含まないと決まっている値)。
    Bare(&'a str),
}

/// CSV の 1 行を足す。値は `,` でつなぎ、行は CRLF で終える (旧システムと同じ書き方)。
pub(super) fn push_line(buf: &mut Vec<u8>, fields: &[Field<'_>]) {
    for (i, field) in fields.iter().enumerate() {
        if i > 0 {
            buf.push(b',');
        }
        match field {
            Field::Quoted(value) => {
                buf.push(b'"');
                buf.extend_from_slice(value.replace('"', "\"\"").as_bytes());
                buf.push(b'"');
            }
            Field::Bare(value) => buf.extend_from_slice(value.as_bytes()),
        }
    }
    buf.extend_from_slice(b"\r\n");
}

/// 人物 ID、作品 ID の書き方: 6 桁にゼロで埋める (`001257`)。
pub(super) fn id6(id: i64) -> String {
    format!("{id:06}")
}

/// CSV body を組み立てる際の共通プリアンブル: BOM + ヘッダー行 (CRLF 区切り)。
///
/// ヘッダーは Ruby の `csv_header` 文字列 (`...\r\n` 終端) と完全一致させたいので、
/// `csv` クレートを使わず手動で BOM とヘッダー文字列をそのまま書き出す。
pub(super) fn write_header(buf: &mut Vec<u8>, header_line: &str) -> Result<()> {
    buf.extend_from_slice(UTF8_BOM);
    buf.extend_from_slice(header_line.as_bytes());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_header_produces_bom_and_header() {
        let mut buf = Vec::new();
        write_header(&mut buf, "a,b,c\r\n").unwrap();
        assert_eq!(&buf[..3], b"\xEF\xBB\xBF");
        assert_eq!(&buf[3..], b"a,b,c\r\n");
    }

    #[test]
    fn encode_sjis_strips_bom() {
        let mut buf = Vec::new();
        write_header(&mut buf, "abc\r\n").unwrap();
        let sjis = encode_sjis(&buf).unwrap();
        assert_eq!(sjis, b"abc\r\n");
    }

    #[test]
    fn encode_sjis_writes_the_dashes_of_jis_and_references_for_the_rest() {
        let mut buf = Vec::new();
        // — (U+2014) and 〜 (U+301C) are 0x815C and 0x8160, as ― and ～ are; é is not in Shift_JIS
        write_header(&mut buf, "—―〜～é\r\n").unwrap();
        let sjis = encode_sjis(&buf).unwrap();
        assert_eq!(sjis, b"\x81\x5C\x81\x5C\x81\x60\x81\x60&#233;\r\n");
    }

    #[test]
    fn encode_sjis_handles_japanese() {
        let mut buf = Vec::new();
        write_header(&mut buf, "テスト\r\n").unwrap();
        let sjis = encode_sjis(&buf).unwrap();
        // Shift_JIS では「テ」=0x83 0x65, 「ス」=0x83 0x58, 「ト」=0x83 0x67
        assert_eq!(sjis, b"\x83\x65\x83\x58\x83\x67\r\n");
    }

    #[test]
    fn a_line_is_written_as_the_old_system_wrote_it() {
        let mut buf = Vec::new();
        push_line(
            &mut buf,
            &[
                Field::Bare(&id6(1257)),
                Field::Quoted("say \"hi\", twice"),
                Field::Quoted(""),
                Field::Bare(""),
                Field::Bare("2020-04-03"),
            ],
        );
        assert_eq!(
            String::from_utf8(buf).unwrap(),
            "001257,\"say \"\"hi\"\", twice\",\"\",,2020-04-03\r\n"
        );
    }

    #[test]
    fn write_zip_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let zip_path = dir.path().join("test.zip");
        let day = time::Date::from_calendar_date(2026, time::Month::July, 26).unwrap();
        write_zip(&zip_path, "test.csv", b"a,b,c\r\n", day).unwrap();

        let bytes = std::fs::read(&zip_path).unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        assert_eq!(archive.len(), 1);
        let mut entry = archive.by_index(0).unwrap();
        assert_eq!(entry.name().unwrap(), "test.csv");
        let modified = entry.last_modified().unwrap();
        assert_eq!(
            (modified.year(), modified.month(), modified.day()),
            (2026, 7, 26)
        );
        let mut content = Vec::new();
        std::io::copy(&mut entry, &mut content).unwrap();
        assert_eq!(content, b"a,b,c\r\n");
    }

    #[test]
    fn write_pair_creates_both_zips() {
        let dir = tempfile::tempdir().unwrap();
        let mut buf = Vec::new();
        write_header(&mut buf, "id,名前\r\n").unwrap();
        push_line(&mut buf, &[Field::Bare("1"), Field::Quoted("テスト")]);
        let day = time::Date::from_calendar_date(2026, time::Month::July, 26).unwrap();
        write_pair(dir.path(), "demo", &buf, day).unwrap();

        assert!(dir.path().join("demo.zip").is_file());
        assert!(dir.path().join("demo_utf8.zip").is_file());

        // UTF-8 zip should retain BOM
        let utf8_bytes = std::fs::read(dir.path().join("demo_utf8.zip")).unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(utf8_bytes)).unwrap();
        let mut entry = archive.by_index(0).unwrap();
        let mut content = Vec::new();
        std::io::copy(&mut entry, &mut content).unwrap();
        assert!(content.starts_with(UTF8_BOM));
    }
}

/// 6 つの zip を本物の Postgres とフィクスチャ (`tests/db/data.sql`) で作り、UTF-8 の 3 つの
/// CSV を `tests/golden/zip/` の保存したものと比べる (SJIS の zip は、中身が同じ CSV の別の文字コード)。
/// 実行の仕方は `commands/export/mod.rs` のテストと同じ (docs/sql.md)。
#[cfg(test)]
mod db_tests {
    use super::*;
    use crate::test_support::{check_golden, manifest, pin_today};
    use std::io::Read;

    #[sqlx::test(fixtures("../../../../../db/schema.sql", "../../../tests/db/data.sql"))]
    async fn zips_match_their_snapshots(pool: PgPool) -> Result<()> {
        let today = pin_today();
        let dir = tempfile::TempDir::new()?;
        generate_all(&pool, dir.path(), today, "https://www.aozora.gr.jp").await?;

        let mut zips: Vec<String> = fs::read_dir(dir.path())?
            .map(|e| e.map(|e| e.file_name().to_string_lossy().into_owned()))
            .collect::<std::io::Result<_>>()?;
        zips.sort();
        assert_eq!(zips.len(), 6, "expected 6 zip files, got {zips:?}");

        let golden = manifest("tests/golden/zip");
        let mut failures = Vec::new();
        for name in zips.iter().filter(|n| n.ends_with("_utf8.zip")) {
            let mut archive = zip::ZipArchive::new(fs::File::open(dir.path().join(name))?)?;
            assert_eq!(archive.len(), 1, "{name} should hold one CSV");
            let mut entry = archive.by_index(0)?;
            let csv_name = entry.name()?.into_owned();
            let mut text = String::new();
            entry.read_to_string(&mut text)?;
            failures.extend(check_golden(
                &csv_name,
                &golden.join(&csv_name),
                &text,
                "UPDATE_GOLDEN=1 DATABASE_URL=... cargo test zips_match",
            ));
        }
        assert!(
            failures.is_empty(),
            "zip contents differ from the snapshots:
{}",
            failures.join(
                "
"
            )
        );
        Ok(())
    }
}

use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;
use time::Date;

#[derive(Parser)]
#[command(name = "komadome")]
#[command(about = "Static site generator for Aozora Bunko", long_about = None)]
#[command(version)]
pub struct Cli {
    /// Path to config file
    #[arg(short, long, default_value = "config/komadome.toml")]
    pub config: PathBuf,

    /// Pin the build date (YYYY-MM-DD) for deterministic output.
    /// Overrides the KOMADOME_BUILD_DATE env var; defaults to the system date.
    #[arg(long, global = true, value_name = "YYYY-MM-DD", value_parser = crate::dates::parse)]
    pub date: Option<Date>,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Build all pages
    Build(BuildArgs),

    /// Build card pages only
    Cards(CardsArgs),

    /// Build person pages only
    People(PeopleArgs),

    /// Build index pages only
    Indexes(IndexesArgs),

    /// Build whatsnew pages only
    Whatsnew(WhatsnewArgs),

    /// Build soramoyou (news) pages only
    Soramoyou(SoramoyouArgs),

    /// Clean output directory with `--data` option to also clean the data directory
    Clean(CleanArgs),

    /// Export data from PostgreSQL to JSONL files
    Export(ExportArgs),

    /// Generate downloadable CSV zip files (basic, extended, unpublished)
    GenerateZip,

    /// Show statistics
    Stats,

    /// Validate templates against contracts
    Validate,

    /// Validate exported data files (JSONL/JSON) against their DTOs
    ValidateData(ValidateDataArgs),

    /// Print the tailwind safelist (dynamic classes) as JSON
    TailwindSafelist,
}

#[derive(Parser)]
pub struct BuildArgs {
    /// Number of parallel jobs
    #[arg(short, long)]
    pub jobs: Option<usize>,
}

#[derive(Parser)]
pub struct CardsArgs {
    /// Number of parallel jobs
    #[arg(short, long)]
    pub jobs: Option<usize>,

    /// Build only specific work ID
    #[arg(long)]
    pub work_id: Option<i64>,
}

#[derive(Parser)]
pub struct PeopleArgs {
    /// Number of parallel jobs
    #[arg(short, long)]
    pub jobs: Option<usize>,

    /// Build only specific person ID
    #[arg(long)]
    pub person_id: Option<i64>,
}

#[derive(Parser)]
pub struct IndexesArgs {
    /// Number of parallel jobs
    #[arg(short, long)]
    pub jobs: Option<usize>,

    /// Index type to build
    #[arg(long, value_enum, default_value_t = IndexType::All)]
    pub r#type: IndexType,
}

/// 生成するインデックスの種別。
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum IndexType {
    Works,
    People,
    All,
}

impl IndexType {
    /// ログ表示用のラベル。
    pub fn label(self) -> &'static str {
        match self {
            IndexType::Works => "works",
            IndexType::People => "people",
            IndexType::All => "all",
        }
    }
}

#[derive(Parser)]
pub struct WhatsnewArgs {
    /// Number of parallel jobs
    #[arg(short, long)]
    pub jobs: Option<usize>,
}

#[derive(Parser)]
pub struct SoramoyouArgs {
    /// Number of parallel jobs
    #[arg(short, long)]
    pub jobs: Option<usize>,
}

#[derive(Parser)]
pub struct ValidateDataArgs {
    /// 人間が目視確認する HTML 検査レポートの出力先 (指定時のみ生成)
    #[arg(long, value_name = "FILE")]
    pub report: Option<PathBuf>,

    /// 各ファイルでサンプル表示するレコード件数
    #[arg(long, default_value_t = 10)]
    pub sample: usize,
}

#[derive(Parser)]
pub struct CleanArgs {
    /// Force clean without confirmation
    #[arg(short, long)]
    pub force: bool,

    /// Also clean the data directory (export results: jsonl / csv_zip)
    #[arg(long)]
    pub data: bool,
}

#[derive(Parser)]
pub struct ExportArgs {
    /// Export specific type only (omit to export everything)
    #[arg(long, value_enum)]
    pub only: Option<ExportTarget>,
}

/// Export対象の種別。`None` のときは全種別を宣言順にエクスポートする。
/// 列挙順は「全件エクスポート」の実行順序を兼ねるので、依存関係に合わせて並べること。
/// CLI 値は従来互換の snake_case を維持する。
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
#[value(rename_all = "snake_case")]
pub enum ExportTarget {
    Masters,
    Cards,
    PersonPages,
    WorkIndexes,
    PersonIndexes,
    Whatsnew,
    News,
    Top,
    WipWorkIndexes,
    WipPersonIndexes,
    PersonAllIndexes,
    ListInp,
}

use anyhow::{Context, Result};
use chrono::NaiveDate;
use serde::Deserialize;
use std::fs;
use std::path::Path;

/// What the build reads from masters.json. The file also lists the master
/// tables (roles, file types, ...); the exported data already carries their
/// names, so they are not read here.
#[derive(Debug, Deserialize)]
pub struct Masters {
    /// The date when JSONL was exported (ISO 8601 format)
    #[serde(default)]
    pub exported_on: Option<String>,
}

impl Masters {
    /// Load masters from JSON file
    pub fn load(path: &Path) -> Result<Self> {
        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read masters file: {}", path.display()))?;

        let masters: Masters = serde_json::from_str(&content)
            .with_context(|| format!("Failed to parse masters file: {}", path.display()))?;

        // exported_on が「存在するが不正フォーマット」の場合はビルド再現性が静かに
        // 壊れるため、ここでエラーにする (欠落は exported_date() で wall-clock に
        // フォールバックして良いが、不正値の黙殺は許さない)。
        if let Some(s) = masters.exported_on.as_deref() {
            NaiveDate::parse_from_str(s, "%Y-%m-%d").with_context(|| {
                format!(
                    "Invalid `exported_on` in masters file {}: {s:?}",
                    path.display()
                )
            })?;
        }

        Ok(masters)
    }

    /// Get the export date as NaiveDate, falling back to today if not set
    pub fn exported_date(&self) -> NaiveDate {
        self.exported_on
            .as_deref()
            .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
            .unwrap_or_else(crate::clock::build_date)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_masters_load_and_lookup() {
        let path = std::path::PathBuf::from(format!(
            "{}/tests/fixtures/masters_data.json",
            env!("CARGO_MANIFEST_DIR")
        ));
        let masters = Masters::load(&path).unwrap();

        assert_eq!(masters.exported_on.as_deref(), Some("2024-06-15"));
        assert_eq!(
            masters.exported_date(),
            NaiveDate::from_ymd_opt(2024, 6, 15).unwrap()
        );
    }
}

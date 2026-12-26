use anyhow::{Context, Result};
use serde::Deserialize;
use std::fs;
use std::path::Path;
use time::Date;

/// When the JSONL files were exported: the `exported_on` of `masters.json`.
///
/// The build reads this date, not the clock, so that building again from the same export
/// gives the same pages ("最終更新日" does not move). `masters.json` also lists the master
/// tables (roles, file types, ...); the exported data already carries their names, so they
/// are not read here.
#[derive(Debug, Deserialize)]
pub struct ExportInfo {
    /// `None` if the file does not say; a value that is not a date is an error.
    #[serde(default, deserialize_with = "optional_date")]
    exported_on: Option<Date>,
}

/// A date as `crate::dates` reads it, or `null`.
fn optional_date<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Option<Date>, D::Error> {
    let text: Option<String> = Option::deserialize(deserializer)?;
    text.map(|text| crate::dates::parse(&text).map_err(serde::de::Error::custom))
        .transpose()
}

impl ExportInfo {
    pub fn load(path: &Path) -> Result<Self> {
        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read masters file: {}", path.display()))?;

        // An `exported_on` that is present but is not a date would silently break the
        // reproducibility of the build, so it is an error, not a fallback to the clock.
        serde_json::from_str(&content)
            .with_context(|| format!("Failed to parse masters file: {}", path.display()))
    }

    /// The export date; the build date if the file has none.
    pub fn date(&self) -> Date {
        self.exported_on.unwrap_or_else(crate::clock::build_date)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load(json: &str) -> Result<ExportInfo> {
        let dir = tempfile::TempDir::new()?;
        let path = dir.path().join("masters.json");
        fs::write(&path, json)?;
        ExportInfo::load(&path)
    }

    #[test]
    fn reads_the_export_date() {
        let path = std::path::PathBuf::from(format!(
            "{}/tests/fixtures/masters_data.json",
            env!("CARGO_MANIFEST_DIR")
        ));
        let info = ExportInfo::load(&path).unwrap();
        assert_eq!(info.date(), crate::dates::ymd(2024, 6, 15));
    }

    /// The fallback itself (`date()` reading the clock) is not run here: the clock is process-wide
    /// and the DB tests pin it (`test_support::pin_today`).
    #[test]
    fn a_missing_date_is_none() {
        assert_eq!(load(r#"{"roles": []}"#).unwrap().exported_on, None);
    }

    #[test]
    fn a_date_that_is_not_a_date_is_an_error() {
        for bad in [r#""2024-13-45""#, r#""yesterday""#, "20240615"] {
            let err = load(&format!(r#"{{"exported_on": {bad}}}"#)).unwrap_err();
            assert!(
                format!("{err:#}").contains("Failed to parse masters file"),
                "{bad}: {err:#}"
            );
        }
    }
}

//! Helpers shared by the snapshot tests (pages in `generator/snapshots.rs`,
//! export output in `commands/export/mod.rs`).

use std::path::{Path, PathBuf};

/// A path under the `crates/komadome` directory.
pub fn manifest(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

/// Whether to rewrite the stored copies instead of comparing (`UPDATE_GOLDEN=1`).
pub fn update_golden() -> bool {
    std::env::var_os("UPDATE_GOLDEN").is_some()
}

/// The first line that differs, for a readable failure.
pub fn first_difference(expected: &str, actual: &str) -> String {
    for (i, (e, a)) in expected.lines().zip(actual.lines()).enumerate() {
        if e != a {
            return format!("line {}:\n  stored: {e}\n  now:    {a}", i + 1);
        }
    }
    format!(
        "one output is a prefix of the other ({} vs {} lines)",
        expected.lines().count(),
        actual.lines().count()
    )
}

/// Compares `actual` with the stored copy at `path`, or writes it when
/// `UPDATE_GOLDEN` is set. Returns a description of the difference, if any.
pub fn check_golden(label: &str, path: &Path, actual: &str, hint: &str) -> Option<String> {
    if update_golden() {
        std::fs::create_dir_all(path.parent().expect("a golden path has a parent"))
            .and_then(|()| std::fs::write(path, actual))
            .unwrap_or_else(|e| panic!("cannot write {}: {e}", path.display()));
        return None;
    }
    match std::fs::read_to_string(path) {
        Ok(expected) if expected == actual => None,
        Ok(expected) => Some(format!("{label}: {}", first_difference(&expected, actual))),
        Err(_) => Some(format!(
            "{label}: no snapshot at {} ({hint})",
            path.display()
        )),
    }
}

/// Pins the build date to the day the DB fixture (`tests/db/data.sql`) assumes, and returns it.
/// Panics if another test already read the clock and pinned a different day.
pub fn pin_today() -> chrono::NaiveDate {
    let today = chrono::NaiveDate::from_ymd_opt(2026, 6, 15).expect("a valid date");
    crate::clock::init(Some(today));
    assert_eq!(
        crate::clock::build_date(),
        today,
        "the build date is already pinned to another day"
    );
    today
}

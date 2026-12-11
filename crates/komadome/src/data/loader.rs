use anyhow::{Context, Result};
use serde::de::DeserializeOwned;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

/// Load all records from a JSONL file.
///
/// 空行スキップ・パース・エラーコンテキスト付与は [`JsonlIterator`] に一本化し、
/// ここはその全件収集ラッパに徹する。
pub fn load_jsonl<T: DeserializeOwned>(path: &Path) -> Result<Vec<T>> {
    JsonlIterator::new(path)?.collect()
}

/// The first record of a JSONL file that satisfies `predicate`, or `None`.
///
/// A line that cannot be read or parsed is an error even if it comes before
/// the match, so a damaged file is not mistaken for a missing record.
pub fn find_jsonl<T: DeserializeOwned>(
    path: &Path,
    mut predicate: impl FnMut(&T) -> bool,
) -> Result<Option<T>> {
    for record in JsonlIterator::new(path)? {
        let record = record?;
        if predicate(&record) {
            return Ok(Some(record));
        }
    }
    Ok(None)
}

/// Iterator over JSONL records (for streaming large files)
pub struct JsonlIterator<T> {
    reader: BufReader<File>,
    line_buffer: String,
    line_num: usize,
    path: String,
    _phantom: std::marker::PhantomData<T>,
}

impl<T: DeserializeOwned> JsonlIterator<T> {
    pub fn new(path: &Path) -> Result<Self> {
        let file = File::open(path)
            .with_context(|| format!("Failed to open JSONL file: {}", path.display()))?;

        Ok(Self {
            reader: BufReader::new(file),
            line_buffer: String::new(),
            line_num: 0,
            path: path.display().to_string(),
            _phantom: std::marker::PhantomData,
        })
    }
}

impl<T: DeserializeOwned> Iterator for JsonlIterator<T> {
    type Item = Result<T>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            self.line_buffer.clear();
            self.line_num += 1;

            match self.reader.read_line(&mut self.line_buffer) {
                Ok(0) => return None, // EOF
                Ok(_) => {
                    if self.line_buffer.trim().is_empty() {
                        continue;
                    }

                    let result = serde_json::from_str(&self.line_buffer).with_context(|| {
                        format!(
                            "Failed to parse JSON at line {} of {}",
                            self.line_num, self.path
                        )
                    });

                    return Some(result);
                }
                Err(e) => {
                    return Some(Err(anyhow::Error::new(e).context(format!(
                        "Failed to read line {} of {}",
                        self.line_num, self.path
                    ))));
                }
            }
        }
    }
}

/// Count lines in a JSONL file
pub fn count_jsonl_lines(path: &Path) -> Result<usize> {
    let file =
        File::open(path).with_context(|| format!("Failed to open file: {}", path.display()))?;

    let reader = BufReader::new(file);
    let mut count = 0;
    for (line_num, line) in reader.lines().enumerate() {
        // 読み取りエラーは握り潰さず伝播する (load_jsonl と方針を揃える)。
        let line = line.with_context(|| {
            format!("Failed to read line {} of {}", line_num + 1, path.display())
        })?;
        if !line.trim().is_empty() {
            count += 1;
        }
    }

    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[derive(Debug, serde::Deserialize, PartialEq)]
    struct TestRecord {
        id: i64,
        name: String,
    }

    #[test]
    fn test_load_jsonl() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, r#"{{"id": 1, "name": "Alice"}}"#).unwrap();
        writeln!(file, r#"{{"id": 2, "name": "Bob"}}"#).unwrap();

        let records: Vec<TestRecord> = load_jsonl(file.path()).unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].id, 1);
        assert_eq!(records[0].name, "Alice");
    }

    #[test]
    fn test_jsonl_iterator() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, r#"{{"id": 1, "name": "Alice"}}"#).unwrap();
        writeln!(file, r#"{{"id": 2, "name": "Bob"}}"#).unwrap();

        let iter: JsonlIterator<TestRecord> = JsonlIterator::new(file.path()).unwrap();
        let records: Vec<TestRecord> = iter.map(|r| r.unwrap()).collect();

        assert_eq!(records.len(), 2);
    }

    #[test]
    fn test_count_jsonl_lines() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, r#"{{"id": 1}}"#).unwrap();
        writeln!(file).unwrap(); // empty line
        writeln!(file, r#"{{"id": 2}}"#).unwrap();

        let count = count_jsonl_lines(file.path()).unwrap();
        assert_eq!(count, 2);
    }
    fn jsonl(lines: &str) -> NamedTempFile {
        let mut file = NamedTempFile::new().unwrap();
        file.write_all(lines.as_bytes()).unwrap();
        file
    }

    #[test]
    fn find_jsonl_returns_the_first_match_or_none() {
        let file = jsonl("{\"id\":1,\"name\":\"a\"}\n{\"id\":2,\"name\":\"b\"}\n");
        let found = find_jsonl(file.path(), |r: &TestRecord| r.id == 2).unwrap();
        assert_eq!(found.unwrap().name, "b");
        assert!(
            find_jsonl(file.path(), |r: &TestRecord| r.id == 9)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn a_damaged_line_is_an_error_not_a_missing_record() {
        // The match comes first; the damaged line after it is not read.
        // A damaged line before it, or when nothing matches, must fail.
        let file = jsonl("{\"id\":1,\"name\":\"a\"}\nnot json\n{\"id\":3,\"name\":\"c\"}\n");

        let err = find_jsonl(file.path(), |r: &TestRecord| r.id == 3).unwrap_err();
        assert!(format!("{err:#}").contains("line 2"), "{err:#}");

        let err = load_jsonl::<TestRecord>(file.path()).unwrap_err();
        assert!(format!("{err:#}").contains("line 2"), "{err:#}");
    }
}

use std::fs;
use std::io::{self, Read};
use std::path::Path;

/// Writes `contents` to `path` unless the file already holds exactly that.
///
/// An unchanged page keeps its modification time, so `rsync -a` (which
/// compares size and time) sends only the pages whose content changed, and
/// the build writes far fewer files. Returns whether the file was written.
pub fn write_if_changed(path: impl AsRef<Path>, contents: impl AsRef<[u8]>) -> io::Result<bool> {
    let (path, contents) = (path.as_ref(), contents.as_ref());
    if unchanged(path, contents)? {
        return Ok(false);
    }
    fs::write(path, contents)?;
    Ok(true)
}

fn unchanged(path: &Path, contents: &[u8]) -> io::Result<bool> {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e),
    };
    if file.metadata()?.len() != contents.len() as u64 {
        return Ok(false);
    }
    let mut existing = Vec::with_capacity(contents.len());
    // Read one byte past the expected length, in case the file grew.
    file.take(contents.len() as u64 + 1)
        .read_to_end(&mut existing)?;
    Ok(existing == contents)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use tempfile::TempDir;

    #[test]
    fn writes_a_new_file_and_a_changed_one_but_not_an_identical_one() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("page.html");

        assert!(write_if_changed(&path, "a").unwrap());
        let first = fs::metadata(&path).unwrap().modified().unwrap();

        std::thread::sleep(Duration::from_millis(20));
        assert!(!write_if_changed(&path, "a").unwrap());
        assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), first);

        assert!(
            write_if_changed(&path, "b").unwrap(),
            "same size, other content"
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), "b");
        assert!(write_if_changed(&path, "bc").unwrap(), "other size");
        assert_eq!(fs::read_to_string(&path).unwrap(), "bc");
    }

    #[test]
    fn a_missing_directory_is_an_error() {
        let dir = TempDir::new().unwrap();
        assert!(write_if_changed(dir.path().join("no/such/page.html"), "a").is_err());
    }
}

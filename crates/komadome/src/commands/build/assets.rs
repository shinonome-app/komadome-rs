use anyhow::Result;
use regex::Regex;
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use super::write_if_changed;
use crate::config::Config;
use crate::generator::site_paths;

/// Rails asset fingerprint pattern: `name-hexhash.ext` (hash is 8+ hex chars).
static FINGERPRINT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(.+)-[0-9a-f]{8,}(\.css(?:\.gz)?|\.js(?:\.gz)?)$")
        .expect("the fingerprint pattern is a valid regex")
});

pub fn copy_assets(config: &Config) -> Result<()> {
    let assets_config = match &config.assets {
        Some(c) => c,
        None => {
            println!("No [assets] config, skipping asset copy");
            return Ok(());
        }
    };

    let output_dir = &config.output.directory;
    let mut copied = 0usize;

    // Copy CSS files and create fingerprint-free aliases
    if let Some(css_dir) = &assets_config.css_dir {
        if css_dir.exists() {
            let assets_out = output_dir.join("assets");
            fs::create_dir_all(&assets_out)?;
            for entry in fs::read_dir(css_dir)? {
                let entry = entry?;
                let path = entry.path();
                if let (true, Some(filename)) = (path.is_file(), path.file_name()) {
                    let dest = assets_out.join(filename);
                    fs::copy(&path, &dest)?;
                    copied += 1;

                    // Create fingerprint-free alias (e.g., tailwind-abc123.css -> tailwind.css)
                    let fname = filename.to_string_lossy();
                    if let Some(base) = strip_fingerprint(&fname) {
                        let alias = assets_out.join(base);
                        if !alias.exists() {
                            fs::copy(&dest, &alias)?;
                        }
                    }
                }
            }
        } else {
            println!("  CSS dir not found: {}", css_dir.display());
        }
    }

    // Copy public images
    if let Some(images_dir) = &assets_config.images_dir {
        if images_dir.exists() {
            let images_out = output_dir.join("images");
            fs::create_dir_all(&images_out)?;
            copy_dir_recursive(images_dir, &images_out, &mut copied)?;
        } else {
            println!("  Images dir not found: {}", images_dir.display());
        }
    }

    // Copy card images
    if let Some(card_images_dir) = &assets_config.card_images_dir {
        if card_images_dir.exists() {
            let cards_images_out = output_dir.join("cards").join("images");
            fs::create_dir_all(&cards_images_out)?;
            copy_dir_recursive(card_images_dir, &cards_images_out, &mut copied)?;
        } else {
            println!("  Card images dir not found: {}", card_images_dir.display());
        }
    }

    // Copy ZIP files
    if let Some(zip_dir) = &assets_config.zip_dir {
        if zip_dir.exists() {
            let index_pages_out = output_dir.join(site_paths::INDEX_PAGES_DIR);
            fs::create_dir_all(&index_pages_out)?;
            copied += copy_zip_files(zip_dir, &index_pages_out)?;
        } else {
            println!("  ZIP dir not found: {}", zip_dir.display());
        }
    }

    if copied > 0 {
        println!("Copied {copied} asset files");
    }
    Ok(())
}

/// Copies the zip files in `zip_dir` to `dest_dir`, and returns how many it wrote.
///
/// `generate-zip` rewrites every zip on every run, but their content changes only when the data
/// or the date does. A zip whose content is already in `dest_dir` is left alone, so that it keeps
/// its modification time and `rsync -a` does not send it again.
fn copy_zip_files(zip_dir: &Path, dest_dir: &Path) -> Result<usize> {
    let mut written = 0;
    for entry in fs::read_dir(zip_dir)? {
        let path = entry?.path();
        let Some(filename) = path.file_name() else {
            continue;
        };
        if !path.is_file() || path.extension().is_none_or(|e| e != "zip") {
            continue;
        }
        if write_if_changed(dest_dir.join(filename), fs::read(&path)?)? {
            written += 1;
        }
    }
    Ok(written)
}

/// Strip Rails asset fingerprint from filename.
/// e.g., "tailwind-ffccb42b.css" -> "tailwind.css"
///       "application-8c3e82af.css.gz" -> "application.css.gz"
fn strip_fingerprint(filename: &str) -> Option<String> {
    FINGERPRINT_RE
        .captures(filename)
        .map(|caps| format!("{}{}", &caps[1], &caps[2]))
}

fn copy_dir_recursive(
    src: &std::path::Path,
    dst: &std::path::Path,
    count: &mut usize,
) -> Result<()> {
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let path = entry.path();
        let dest_path = dst.join(entry.file_name());
        if path.is_dir() {
            fs::create_dir_all(&dest_path)?;
            copy_dir_recursive(&path, &dest_path, count)?;
        } else {
            fs::copy(&path, &dest_path)?;
            *count += 1;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use tempfile::TempDir;

    #[test]
    fn a_zip_with_the_same_content_keeps_its_modification_time() {
        let (src, dest) = (TempDir::new().unwrap(), TempDir::new().unwrap());
        let modified = |name: &str| {
            fs::metadata(dest.path().join(name))
                .unwrap()
                .modified()
                .unwrap()
        };
        fs::write(src.path().join("same.zip"), "a").unwrap();
        fs::write(src.path().join("changed.zip"), "b").unwrap();
        fs::write(src.path().join("list.csv"), "not a zip").unwrap();

        assert_eq!(copy_zip_files(src.path(), dest.path()).unwrap(), 2);
        assert!(!dest.path().join("list.csv").exists());
        let (same, changed) = (modified("same.zip"), modified("changed.zip"));

        // generate-zip writes both again; only one of them has other content.
        std::thread::sleep(Duration::from_millis(20));
        fs::write(src.path().join("same.zip"), "a").unwrap();
        fs::write(src.path().join("changed.zip"), "c").unwrap();

        assert_eq!(copy_zip_files(src.path(), dest.path()).unwrap(), 1);
        assert_eq!(modified("same.zip"), same);
        assert!(modified("changed.zip") > changed);
        assert_eq!(fs::read(dest.path().join("changed.zip")).unwrap(), b"c");
    }
}

//! The layout of the generated site: where each page is written and how pages are linked.
//!
//! These names and paths were spread over every builder and build command. A page is written
//! in one place and linked from another (the templates, the other pages), so the two must agree;
//! keeping them here gives the layout one source.
//!
//! (The links written in the templates themselves, such as `/index_pages/whatsnew{[ page ]}.html`,
//! follow the same rules and have to be changed together with this file.)

use anyhow::{Result, anyhow};

// --- directories (under the output directory) ---

/// The index pages (lists of works and people, what's new, the static indexes).
pub const INDEX_PAGES_DIR: &str = "index_pages";
/// The そらもよう (news) pages.
pub const SORAMOYOU_DIR: &str = "soramoyou";

// --- fixed file names ---

/// The top page, at the root of the output directory.
pub const TOP_PAGE: &str = "index.html";
/// The static indexes, under `INDEX_PAGES_DIR`.
pub const INDEX_TOP_PAGE: &str = "index_top.html";
pub const INDEX_ALL_PAGE: &str = "index_all.html";
pub const PERSON_ALL_PAGE: &str = "person_all.html";
pub const PERSON_ALL_ALL_PAGE: &str = "person_all_all.html";
pub const PERSON_INP_ALL_PAGE: &str = "person_inp_all.html";

// --- cards ---

/// The directory of a person's cards: the person id, zero-padded to 6 digits.
pub fn card_person_dir(person_id: i64) -> String {
    format!("{person_id:06}")
}

/// The path of a card page under the output directory, e.g. `cards/000001/card12345.html`.
pub fn card_relative_path(person_id: i64, work_id: i64) -> String {
    format!("cards/{}/card{}.html", card_person_dir(person_id), work_id)
}

/// The directory of the card a work links to: its first author's.
///
/// A work that is listed with a link to its card must have an author. Without one the URL cannot
/// be built (an empty directory would give `/cards//card1.html`, a dead link), so the data is
/// wrong and this is an error, not a fallback.
pub fn card_dir(work_id: i64, card_person_id: Option<i64>) -> Result<String> {
    card_person_id.map(card_person_dir).ok_or_else(|| {
        anyhow!("work {work_id} has no author, so the URL of its card cannot be built")
    })
}

/// The site-absolute URL of the card a work links to, e.g. `/cards/000001/card12345.html`.
pub fn card_url(work_id: i64, card_person_id: Option<i64>) -> Result<String> {
    Ok(format!(
        "/cards/{}/card{work_id}.html",
        card_dir(work_id, card_person_id)?
    ))
}

// --- files of a work ---

/// The name a file is published under, in `/cards/<person>/files/`.
///
/// Files registered long ago have no name stored (`workfiles.filename` is NULL or empty). The
/// published site names them from the id of the work and two extensions, that of the file type
/// and that of the compression:
///
/// - text with ruby (`rtxt`): `<work>_ruby.<compression>`, or `<work>_ruby.txt` when not compressed;
/// - any other type: `<work>_<type>.<compression>`, or `<work>.<type>` when not compressed.
///
/// So work 5 has `5.ebk`, and work 1078 has `1078_ruby.zip`, `1078_txt.zip` and `1078.html`.
/// Without a file type there is nothing to name the file from, and the name stays missing.
pub fn workfile_name(
    work_id: i64,
    filename: Option<&str>,
    filetype_extension: Option<&str>,
    compresstype_extension: Option<&str>,
) -> Option<String> {
    if let Some(name) = filename.filter(|name| !name.is_empty()) {
        return Some(name.to_string());
    }
    let file_ext = filetype_extension.filter(|ext| !ext.is_empty())?;
    // "none" is the extension of the "not compressed" row of compresstypes.
    let archive_ext = compresstype_extension.filter(|ext| !ext.is_empty() && *ext != "none");
    Some(match (file_ext, archive_ext) {
        ("rtxt", None) => format!("{work_id}_ruby.txt"),
        ("rtxt", Some(archive)) => format!("{work_id}_ruby.{archive}"),
        (_, None) => format!("{work_id}.{file_ext}"),
        (_, Some(archive)) => format!("{work_id}_{file_ext}.{archive}"),
    })
}

/// The anchor of a news entry on its page (`#000537`).
pub fn news_anchor(id: i64) -> String {
    format!("{id:06}")
}

// --- file names of the pages under `INDEX_PAGES_DIR` ---

/// A person's page.
pub fn person_page_filename(person_id: i64) -> String {
    format!("person{person_id}.html")
}

/// 公開中 作家リスト, one kana column.
pub fn person_index_filename(kana_column: &str) -> String {
    format!("person_{kana_column}.html")
}

/// 登録全作家 作家リスト, one kana column.
pub fn person_all_index_filename(kana_column: &str) -> String {
    format!("person_all_{kana_column}.html")
}

/// 作業中 作家リスト, one kana column.
pub fn wip_person_index_filename(kana_column: &str) -> String {
    format!("person_inp_{kana_column}.html")
}

/// 公開中 作品一覧, one kana and page.
pub fn work_index_filename(kana_symbol: &str, page: usize) -> String {
    format!("sakuhin_{kana_symbol}{page}.html")
}

/// 作業中 作品一覧, one kana and page.
pub fn wip_work_index_filename(kana_symbol: &str, page: usize) -> String {
    format!("sakuhin_inp_{kana_symbol}{page}.html")
}

/// 作業中 作家別 作品一覧, one person and page.
pub fn list_inp_filename(person_id: i64, page: usize) -> String {
    format!("list_inp{person_id}_{page}.html")
}

/// 新規公開作品, the current year.
pub fn whatsnew_index_filename(page: usize) -> String {
    format!("whatsnew{page}.html")
}

/// 新規公開作品, a past year.
pub fn whatsnew_year_filename(year: i32, page: usize) -> String {
    format!("whatsnew_{year}_{page}.html")
}

// --- file names of the pages under `SORAMOYOU_DIR` ---

/// The index of the current year, under `SORAMOYOU_DIR`.
pub const SORAMOYOU_INDEX_PAGE: &str = "soramoyouindex.html";

/// The first year the soramoyou pages link to ("1997年のそらもよう").
pub const SORAMOYOU_FIRST_YEAR: i32 = 1997;

/// The first year whose soramoyou page is generated. The database has the news from late 2001
/// on; the pages of 1997 to 2001 are files written by hand, which the published site keeps as
/// they are (the old system never generated them). Generating them would write pages with no
/// news, or with a few, over those files. So the pages of the years before this one are not
/// built, and not exported; they are still linked, and are put on the site as static files.
pub const SORAMOYOU_FIRST_GENERATED_YEAR: i32 = 2002;

pub fn soramoyou_year_filename(year: i32) -> String {
    format!("soramoyou{year}.html")
}

/// The page to link to for the news of `year`, on a site built in `current_year`: the index for
/// the current year, the page of the year for a past one. The published site links this way
/// (the old system's update_main.php), and has no page named after the current year.
pub fn soramoyou_page_filename(year: i32, current_year: i32) -> String {
    if year == current_year {
        SORAMOYOU_INDEX_PAGE.to_string()
    } else {
        soramoyou_year_filename(year)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The layout is a contract with the published site (and its links), so each name is pinned.
    #[test]
    fn file_names_follow_the_layout_of_the_site() {
        assert_eq!(person_page_filename(101), "person101.html");
        assert_eq!(person_index_filename("ka"), "person_ka.html");
        assert_eq!(person_all_index_filename("ka"), "person_all_ka.html");
        assert_eq!(wip_person_index_filename("ka"), "person_inp_ka.html");
        assert_eq!(work_index_filename("ka", 2), "sakuhin_ka2.html");
        assert_eq!(wip_work_index_filename("ka", 2), "sakuhin_inp_ka2.html");
        assert_eq!(list_inp_filename(101, 3), "list_inp101_3.html");
        assert_eq!(whatsnew_index_filename(2), "whatsnew2.html");
        assert_eq!(whatsnew_year_filename(2023, 4), "whatsnew_2023_4.html");
        assert_eq!(SORAMOYOU_INDEX_PAGE, "soramoyouindex.html");
        assert_eq!(soramoyou_year_filename(2023), "soramoyou2023.html");
    }

    #[test]
    fn card_paths_pad_the_person_to_six_digits() {
        assert_eq!(card_person_dir(100), "000100");
        assert_eq!(card_person_dir(1234567), "1234567");
        assert_eq!(
            card_relative_path(100, 12345),
            "cards/000100/card12345.html"
        );
        assert_eq!(
            card_url(12345, Some(100)).unwrap(),
            "/cards/000100/card12345.html"
        );
    }

    #[test]
    fn a_card_url_cannot_be_built_without_an_author() {
        for result in [card_dir(7, None), card_url(7, None)] {
            let err = result.unwrap_err().to_string();
            assert!(err.contains("work 7 has no author"), "{err}");
        }
    }

    #[test]
    fn the_news_of_the_current_year_are_on_the_index_page() {
        assert_eq!(soramoyou_page_filename(2026, 2026), "soramoyouindex.html");
        assert_eq!(soramoyou_page_filename(2025, 2026), "soramoyou2025.html");
        // On January 1 the news of the year that has just ended move to the page of that year.
        assert_eq!(soramoyou_page_filename(2026, 2027), "soramoyou2026.html");
    }

    #[test]
    fn news_anchor_zero_pads_the_id() {
        assert_eq!(news_anchor(537), "000537");
        assert_eq!(news_anchor(1), "000001");
        assert_eq!(news_anchor(1234567), "1234567");
    }

    #[test]
    fn a_stored_name_is_used_as_it_is() {
        assert_eq!(
            workfile_name(5, Some("5_ruby_21311.zip"), Some("rtxt"), Some("zip")).as_deref(),
            Some("5_ruby_21311.zip")
        );
    }

    /// The names the published site gives the files that have none stored (its bookcard.php).
    #[test]
    fn a_file_without_a_name_is_named_from_the_work_and_the_extensions() {
        let name = |file_ext, archive_ext| workfile_name(1078, None, file_ext, archive_ext);
        // text with ruby
        assert_eq!(
            name(Some("rtxt"), Some("zip")).as_deref(),
            Some("1078_ruby.zip")
        );
        assert_eq!(
            name(Some("rtxt"), Some("none")).as_deref(),
            Some("1078_ruby.txt")
        );
        // the other types
        assert_eq!(
            name(Some("txt"), Some("zip")).as_deref(),
            Some("1078_txt.zip")
        );
        assert_eq!(
            name(Some("html"), Some("none")).as_deref(),
            Some("1078.html")
        );
        assert_eq!(name(Some("ebk"), Some("none")).as_deref(), Some("1078.ebk"));
        assert_eq!(
            name(Some("ttz"), Some("zip")).as_deref(),
            Some("1078_ttz.zip")
        );
    }

    #[test]
    fn an_empty_name_and_a_missing_compression_count_as_none() {
        assert_eq!(
            workfile_name(5, Some(""), Some("ebk"), None).as_deref(),
            Some("5.ebk")
        );
        assert_eq!(
            workfile_name(5, Some(""), Some("ebk"), Some("")).as_deref(),
            Some("5.ebk")
        );
    }

    #[test]
    fn a_file_without_a_name_and_without_a_type_has_no_name() {
        assert_eq!(workfile_name(5, None, None, Some("zip")), None);
        assert_eq!(workfile_name(5, Some(""), Some(""), None), None);
    }
}

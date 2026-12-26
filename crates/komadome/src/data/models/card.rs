use serde::{Deserialize, Serialize};

use super::site::SiteInfo;

/// Author info embedded in card data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorInfo {
    pub id: i64,
    pub name: String,
    pub name_kana: String,
    pub copyright_flag: bool,
}

/// Translator/Editor info (no copyright_flag)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonRef {
    pub id: i64,
    pub name: String,
    pub name_kana: String,
}

/// Workfile info embedded in card data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkfileInfo {
    pub id: i64,
    pub filename: Option<String>,
    pub filesize: Option<i32>,
    pub filetype: Option<String>,
    pub filetype_id: i64,
    pub is_html: bool,
    pub compresstype: Option<String>,
    pub charset: Option<String>,
    pub file_encoding: Option<String>,
    pub url: Option<String>,
    pub registered_on: Option<String>,
    pub last_updated_on: Option<String>,
}

/// Original book info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OriginalBookInfo {
    pub title: String,
    pub publisher: Option<String>,
    pub first_pubdate: Option<String>,
    pub input_edition: Option<String>,
    pub proof_edition: Option<String>,
    /// The public note (備考) of the book. The secret memo is never exported.
    pub note: Option<String>,
    pub booktype: Option<String>,
    pub booktype_id: Option<i64>,
}

/// Work worker info (入力者・校正者)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkWorkerInfo {
    pub name: Option<String>,
    pub role: Option<String>,
}

/// Bibclass info (分類)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BibclassInfo {
    pub name: String,
    pub num: String,
    pub note: Option<String>,
}

/// Work person detail info (for 作家データ section)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkPersonDetail {
    pub role_name: String,
    pub person_id: i64,
    pub name: String,
    pub name_kana: String,
    pub name_en: Option<String>,
    pub born_on: Option<String>,
    pub died_on: Option<String>,
    pub description: Option<String>,
    pub copyright_flag: bool,
}

/// Card data (pre-joined for efficient page generation)
/// From cards.jsonl
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardData {
    pub work_id: i64,
    pub person_id: i64,
    pub title: String,
    pub title_kana: Option<String>,
    pub subtitle: Option<String>,
    pub subtitle_kana: Option<String>,
    pub original_title: Option<String>,
    pub collection: Option<String>,
    pub collection_kana: Option<String>,
    pub kana_type: Option<String>,
    pub started_on: Option<String>,
    /// The work's note, without the old `link.js` tag. `None` when the work has no note at all:
    /// the card then has no 備考 row. `Some("")` when the note was only that tag: the row is
    /// there, with the links alone (as on the published site, where the tag draws them).
    pub note: Option<String>,
    pub first_appearance: Option<String>,
    pub description: Option<String>,
    pub authors: Vec<AuthorInfo>,
    pub translators: Vec<PersonRef>,
    pub editors: Vec<PersonRef>,
    pub workfiles: Vec<WorkfileInfo>,
    pub original_books: Vec<OriginalBookInfo>,
    pub work_workers: Vec<WorkWorkerInfo>,
    pub bibclasses: Vec<BibclassInfo>,
    pub sites: Vec<SiteInfo>,
    pub work_people_details: Vec<WorkPersonDetail>,
}

impl CardData {
    /// Check if any related person (of any role) has copyright.
    /// `work_people_details` holds every author/translator/editor for the work.
    pub fn has_copyright(&self) -> bool {
        self.work_people_details.iter().any(|wp| wp.copyright_flag)
    }
}

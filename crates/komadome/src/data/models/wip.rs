use serde::{Deserialize, Serialize};

use super::kana_index::{KanaIndexData, KanaIndexSection};
use super::pagination::Pagination;
use super::person::OtherBasePerson;

/// WIP Work index data (for WIP index pages)
/// From wip_work_indexes.jsonl
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WipWorkIndexData {
    pub kana_symbol: String,
    #[serde(flatten)]
    pub pagination: Pagination,
    pub works: Vec<WipWorkIndexItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WipWorkIndexItem {
    pub id: i64,
    pub title: String,
    pub subtitle: Option<String>,
    pub kana_type_name: Option<String>,
    /// The authors, each with the person id ("田山 花袋(214)"), one on a line. `None` without one.
    pub author_text: Option<String>,
    /// The base name (基本人物) of each author that has one, with its person id, one on a line.
    pub base_author_text: Option<String>,
    #[serde(flatten)]
    pub details: WipWorkDetails,
}

/// What a work-in-progress list says about a work besides its title: who is working on it,
/// its status, and its teihon (底本). Shared by the WIP work index and the per-person list.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WipWorkDetails {
    /// Everyone who is not an author (翻訳者名等), each with the person id, one on a line.
    pub translator_text: Option<String>,
    /// The inputers, joined by "、" (and the proofreaders likewise).
    pub inputer_text: Option<String>,
    pub proofreader_text: Option<String>,
    pub work_status_name: Option<String>,
    pub started_on: Option<String>,
    pub teihon_title: Option<String>,
    pub teihon_publisher: Option<String>,
    pub teihon_input_edition: Option<String>,
}

/// WIP Person index data (from wip_person_indexes.jsonl)
pub type WipPersonIndexData = KanaIndexData<WipPersonItem>;
pub type WipPersonSection = KanaIndexSection<WipPersonItem>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WipPersonItem {
    pub id: i64,
    pub name: String,
    pub unpublished_count: i64,
    pub copyright_flag: bool,
    /// The base people (基本人物) of an alias: the list shows them as "(→name)".
    #[serde(default)]
    pub base_people: Vec<OtherBasePerson>,
}

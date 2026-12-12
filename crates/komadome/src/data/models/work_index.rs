use serde::{Deserialize, Serialize};

use super::pagination::Pagination;

/// Work index data (for index pages)
/// From work_indexes.jsonl
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkIndexData {
    pub kana_symbol: String,
    #[serde(flatten)]
    pub pagination: Pagination,
    pub works: Vec<WorkIndexItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkIndexItem {
    pub id: i64,
    pub title: String,
    pub title_kana: Option<String>,
    pub subtitle: Option<String>,
    pub author_name: Option<String>,
    pub person_id: Option<i64>,
    pub card_person_id: Option<i64>,
    pub kana_type: Option<String>,
    pub author_text: Option<String>,
    pub base_author_text: Option<String>,
    pub translator_text: Option<String>,
}

use serde::{Deserialize, Serialize};

use super::pagination::Pagination;
use super::wip::WipWorkDetails;

/// List Inp data (per-person WIP work lists)
/// From list_inp.jsonl
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListInpData {
    pub person_id: i64,
    pub person_name: String,
    #[serde(flatten)]
    pub pagination: Pagination,
    pub works: Vec<ListInpWorkItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListInpWorkItem {
    pub id: i64,
    pub title: String,
    pub subtitle: Option<String>,
    pub kana_type_name: Option<String>,
    #[serde(flatten)]
    pub details: WipWorkDetails,
}

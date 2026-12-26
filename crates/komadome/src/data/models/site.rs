use serde::{Deserialize, Serialize};

/// A related site (関連サイト), shared by the card and the person page.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SiteInfo {
    pub name: Option<String>,
    pub url: Option<String>,
    /// The public note (備考) of the site.
    pub note: Option<String>,
}

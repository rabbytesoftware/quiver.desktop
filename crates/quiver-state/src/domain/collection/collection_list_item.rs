use serde::{Deserialize, Serialize};

use super::CollectionMedia;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectionListItem {
    pub namespace: String,
    pub name: String,
    pub description: String,
    pub tags: Vec<String>,
    pub followed: bool,
    pub arrow_count: usize,
    pub media: CollectionMedia,
}

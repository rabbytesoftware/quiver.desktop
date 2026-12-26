use serde::{Deserialize, Serialize};

use super::{CollectionArrow, CollectionListItem, CollectionMedia};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectionDetail {
    pub item: CollectionListItem,
    pub url: Option<String>,
    pub maintainers: Vec<String>,
    pub media: CollectionMedia,
    pub arrows: Vec<CollectionArrow>,
}

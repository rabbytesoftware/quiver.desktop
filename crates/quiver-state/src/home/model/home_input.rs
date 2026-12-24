use crate::domain::{ArrowEntry, CollectionListItem, Home};
use crate::store::CatalogStatus;

pub struct HomeInput<'a> {
    pub arrows: &'a [ArrowEntry],
    pub collections: &'a [CollectionListItem],
    pub home: Option<&'a Home>,
    pub category: Option<&'a str>,
    pub catalog: CatalogStatus,
    pub is_connected: bool,
    pub collections_loading: bool,
    pub home_loading: bool,
    pub home_failed: bool,
    pub show_self_components: bool,
}

impl HomeInput<'_> {
    pub(super) fn is_unreachable(&self) -> bool {
        let has_no_shelves = self.home_failed && self.home.is_none();
        let has_no_library = !self.is_connected && self.catalog == CatalogStatus::Error;
        self.arrows.is_empty() && (has_no_shelves || has_no_library)
    }

    pub(super) fn is_loading(&self) -> bool {
        self.catalog == CatalogStatus::Loading || self.collections_loading || self.home_loading
    }
}

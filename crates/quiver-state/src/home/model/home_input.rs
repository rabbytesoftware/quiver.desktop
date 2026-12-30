use crate::domain::{ArrowEntry, CollectionListItem, Home};
use crate::home::shelves::is_snapshot_empty;
use crate::store::CatalogStatus;

pub struct HomeInput<'a> {
    pub arrows: &'a [ArrowEntry],
    pub collections: &'a [CollectionListItem],
    pub home: Option<&'a Home>,
    pub category: Option<&'a str>,
    pub catalog: CatalogStatus,
    pub is_connected: bool,
    pub collections_loading: bool,
    pub home_failed: bool,
    pub show_self_components: bool,
    pub only_for: Option<&'a str>,
}

impl HomeInput<'_> {
    pub(super) fn is_unreachable(&self) -> bool {
        let has_no_shelves = self.home_failed && self.home.is_none();
        self.arrows.is_empty() && (has_no_shelves || self.has_lost_core())
    }

    pub(super) fn is_awaiting_home(&self) -> bool {
        let Some(home) = self.home else {
            return !self.home_failed && !self.has_lost_core();
        };
        home.refreshing && is_snapshot_empty(self.home)
    }

    fn has_lost_core(&self) -> bool {
        !self.is_connected && self.catalog == CatalogStatus::Error
    }

    pub(super) fn is_loading(&self) -> bool {
        self.catalog == CatalogStatus::Loading || self.collections_loading
    }
}

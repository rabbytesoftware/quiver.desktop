use crate::domain::{CollectionListItem, Home};
use crate::library::LibraryArrow;

pub struct HomeInput<'a> {
    pub arrows: &'a [LibraryArrow],
    pub collections: &'a [CollectionListItem],
    pub home: Option<&'a Home>,
    pub category: Option<&'a str>,
    pub catalog_loading: bool,
    pub collections_loading: bool,
    pub home_loading: bool,
    pub show_self_components: bool,
}

impl HomeInput<'_> {
    pub(super) fn is_loading(&self) -> bool {
        self.catalog_loading || self.collections_loading || self.home_loading
    }
}

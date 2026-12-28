use super::resolve::is_address_of;
use crate::domain::{ArrowEntry, SearchEntry};
use crate::library::is_listed;

#[derive(Clone, Copy)]
pub(super) struct AskedFor<'a> {
    pub words: &'a str,
    pub library: &'a [ArrowEntry],
    pub only_for: Option<&'a str>,
}

impl AskedFor<'_> {
    pub(super) fn lists(
        &self,
        found: &SearchEntry,
    ) -> bool {
        is_listed(found, self.library, self.only_for) || is_address_of(self.words, found)
    }

    pub(super) fn left_out<'e>(
        &self,
        found: impl IntoIterator<Item = &'e SearchEntry>,
    ) -> Vec<&'e SearchEntry> {
        let found = found.into_iter();
        found.filter(|found| !self.lists(found)).collect()
    }
}

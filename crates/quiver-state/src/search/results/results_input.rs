use super::super::app_page::AppPage;
use super::super::narrow::Selection;
use super::super::sort::SortKey;
use crate::domain::{DiscoverySummary, SearchEntry};
use crate::store::SearchPhase;
use crate::tile::MarksBook;

pub struct ResultsInput<'a> {
    pub query: &'a str,
    pub app_page: Option<&'a AppPage<'a>>,
    pub phase: SearchPhase,
    pub local: &'a [SearchEntry],
    pub streamed: &'a [SearchEntry],
    pub marks: &'a MarksBook,
    pub summary: Option<&'a DiscoverySummary>,
    pub local_error: bool,
    pub pass_failed: bool,
    pub show_self_components: bool,
    pub selection: &'a Selection,
    pub sort: SortKey,
}

impl ResultsInput<'_> {
    pub(super) fn has_no_words(&self) -> bool {
        self.query.trim().is_empty()
    }
}

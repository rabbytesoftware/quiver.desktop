use super::{EmptyState, SourceLine};
use crate::domain::SearchEntry;
use crate::i18n::Key;
use crate::library::ListedArrow;
use crate::search::offered::FacetColumn;

#[derive(Clone, PartialEq, Debug)]
pub struct ResultsModel {
    pub count: usize,
    pub count_label: Key,
    pub vault: Vec<ListedArrow>,
    pub vault_title: Key,
    pub network: Vec<ListedArrow>,
    pub discovering: bool,
    pub total: usize,
    pub narrowed_to_nothing: bool,
    pub show_header: bool,
    pub searching: bool,
    pub pass_failed: bool,
    pub sortable: bool,
    pub source_line: Option<SourceLine>,
    pub empty: Option<EmptyState>,
    pub facets: FacetColumn,
    pub answer: Vec<SearchEntry>,
}

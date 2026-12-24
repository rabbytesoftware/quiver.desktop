use super::{EmptyState, SourceLine};
use crate::domain::SearchEntry;
use crate::i18n::{en::search as text, Key};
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
    pub narrowed_to_nothing: bool,
    pub searching: bool,
    pub pass_failed: bool,
    pub sortable: bool,
    pub source_line: Option<SourceLine>,
    pub empty: Option<EmptyState>,
    pub facets: FacetColumn,
    pub answer: Vec<SearchEntry>,
}

impl Default for ResultsModel {
    fn default() -> Self {
        Self {
            count: 0,
            count_label: text::RESULTS_COUNT,
            vault: Vec::new(),
            vault_title: text::SHELF_VAULT,
            network: Vec::new(),
            discovering: false,
            narrowed_to_nothing: false,
            searching: false,
            pass_failed: false,
            sortable: false,
            source_line: None,
            empty: None,
            facets: FacetColumn::default(),
            answer: Vec::new(),
        }
    }
}

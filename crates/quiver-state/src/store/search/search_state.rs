use super::{SearchJob, SearchPhase};
use crate::domain::{DiscoverySummary, SearchEntry};
use crate::tile::MarksBook;

#[derive(Debug, Clone, PartialEq)]
pub struct SearchState {
    pub query: String,
    pub extends: Option<String>,
    pub marks: MarksBook,
    pub phase: SearchPhase,
    pub local: Vec<SearchEntry>,
    pub streamed: Vec<SearchEntry>,
    pub job: Option<SearchJob>,
    pub summary: Option<DiscoverySummary>,
    pub local_error: bool,
    pub pass_failed: bool,
    pub submit_query: Option<String>,
    pub restore_query: Option<String>,
}

impl Default for SearchState {
    fn default() -> Self {
        Self {
            query: String::new(),
            extends: None,
            marks: MarksBook::default(),
            phase: SearchPhase::Idle,
            local: vec![],
            streamed: vec![],
            job: None,
            summary: None,
            local_error: false,
            pass_failed: false,
            submit_query: None,
            restore_query: None,
        }
    }
}

impl SearchState {
    pub(super) fn clear_results(&mut self) {
        self.phase = SearchPhase::Idle;
        self.local.clear();
        self.marks = MarksBook::default();
        self.streamed.clear();
        self.job = None;
        self.summary = None;
        self.local_error = false;
        self.pass_failed = false;
    }
}

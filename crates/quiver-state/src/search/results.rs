mod empty_state;
mod results_input;
mod source_line;

use std::collections::BTreeSet;

use super::narrow::{apply_selection, is_narrowed};
use super::offered::{offered_facets, FacetColumn};
use super::relevance::relevant_local;
use super::sort::sort_entries;
use crate::domain::{is_held, is_quiver_own_component, DiscoverySummary, SearchEntry};
use crate::i18n::{en::search as text, Key};
use crate::namespace::bare_namespace;
use crate::store::SearchPhase;
use crate::tile::MarksBook;

pub use empty_state::EmptyState;
pub use results_input::ResultsInput;
pub use source_line::SourceLine;

#[derive(Clone, PartialEq, Debug)]
pub struct ResultsModel {
    pub count: usize,
    pub count_label: Key,
    pub vault: Vec<SearchEntry>,
    pub vault_title: Key,
    pub network: Vec<SearchEntry>,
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

pub fn build_results(input: &ResultsInput<'_>) -> ResultsModel {
    let installed = input
        .app_page
        .map(|page| page.installed())
        .unwrap_or_default();
    let marks = known_marks(input);
    let answer = whole_answer(input, &installed);
    let narrowed = apply_selection(&answer, input.selection, &marks);
    let shown = sort_entries(&narrowed, input.sort);
    let count = shown.len();
    let (vault, network) = split_shelves(input, shown, &installed);
    let discovering = input.phase == SearchPhase::Discovering;
    ResultsModel {
        count,
        count_label: count_label(input),
        vault,
        vault_title: vault_title(input),
        network,
        discovering,
        total: answer.len(),
        narrowed_to_nothing: count == 0 && !answer.is_empty(),
        show_header: !input.query.is_empty() || input.app_page.is_some(),
        searching: discovering,
        pass_failed: input.pass_failed,
        sortable: is_settled(input),
        source_line: input.summary.map(source_line),
        empty: empty_state(input, &answer),
        facets: facets(input, &answer, &marks),
        answer,
    }
}

fn known_marks(input: &ResultsInput<'_>) -> MarksBook {
    let mut marks = input
        .app_page
        .map(|page| page.library_marks())
        .unwrap_or_default();
    marks.merge(input.marks);
    marks
}

fn whole_answer(
    input: &ResultsInput<'_>,
    installed: &[SearchEntry],
) -> Vec<SearchEntry> {
    let kept: Vec<SearchEntry> = installed.iter().chain(input.local).cloned().collect();
    let relevant = relevant_local(&kept, input.query);
    let mut seen = BTreeSet::new();
    relevant
        .into_iter()
        .chain(input.streamed.iter().cloned())
        .filter(|entry| input.show_self_components || !is_quiver_own_component(&entry.namespace))
        .filter(|entry| seen.insert(bare_namespace(&entry.namespace).to_owned()))
        .collect()
}

fn split_shelves(
    input: &ResultsInput<'_>,
    shown: Vec<SearchEntry>,
    installed: &[SearchEntry],
) -> (Vec<SearchEntry>, Vec<SearchEntry>) {
    let is_installed = |entry: &SearchEntry| {
        let bare = bare_namespace(&entry.namespace);
        installed.iter().any(|kept| kept.namespace == bare)
    };
    shown.into_iter().partition(|entry| match input.app_page {
        Some(_) => is_installed(entry),
        None => is_held(entry),
    })
}

fn count_label(input: &ResultsInput<'_>) -> Key {
    let is_whole_page = input.has_no_words() && !is_narrowed(input.selection);
    match input.app_page {
        Some(_) if is_whole_page => text::EXTENSIONS_COUNT,
        _ => text::RESULTS_COUNT,
    }
}

fn vault_title(input: &ResultsInput<'_>) -> Key {
    match input.app_page {
        Some(_) => text::SHELF_INSTALLED,
        None => text::SHELF_VAULT,
    }
}

fn is_settled(input: &ResultsInput<'_>) -> bool {
    let has_only_installed = input.app_page.is_some() && input.has_no_words();
    has_only_installed || matches!(input.phase, SearchPhase::Settled | SearchPhase::Local)
}

fn facets(
    input: &ResultsInput<'_>,
    answer: &[SearchEntry],
    marks: &MarksBook,
) -> FacetColumn {
    let accepts = input.app_page.map_or(&[][..], |page| page.accepts);
    let asked: Vec<&str> = input
        .summary
        .map(|summary| {
            let hosts = summary.providers.iter();
            hosts.map(|provider| provider.host.as_str()).collect()
        })
        .unwrap_or_default();
    offered_facets(answer, marks, accepts, &asked, input.selection)
}

fn source_line(summary: &DiscoverySummary) -> SourceLine {
    SourceLine {
        sources: summary.providers.len(),
        unavailable: unavailable_sources(Some(summary)),
    }
}

fn unavailable_sources(summary: Option<&DiscoverySummary>) -> usize {
    summary.map_or(0, |summary| {
        let providers = summary.providers.iter();
        providers.filter(|provider| !provider.ok).count()
    })
}

fn empty_state(
    input: &ResultsInput<'_>,
    answer: &[SearchEntry],
) -> Option<EmptyState> {
    if !answer.is_empty() {
        return None;
    }
    if input.local_error {
        return Some(EmptyState::Unreachable);
    }
    if input.has_no_words() {
        return Some(EmptyState::Idle);
    }
    let is_still_asking = matches!(
        input.phase,
        SearchPhase::Idle | SearchPhase::Local | SearchPhase::Discovering
    );
    if is_still_asking || input.pass_failed {
        return None;
    }
    match unavailable_sources(input.summary) {
        0 => Some(EmptyState::EmptyEverywhere),
        _ => Some(EmptyState::WithRefusal),
    }
}

#[cfg(test)]
mod tests;

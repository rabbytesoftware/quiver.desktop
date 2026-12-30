use super::super::app_page::AppPage;
use super::super::asked_for::AskedFor;
use super::super::narrow::Selection;
use super::super::sort::SortKey;
use super::SourceLine;
use crate::domain::{ArrowEntry, DiscoverySummary, SearchEntry};
use crate::store::SearchPhase;

#[derive(Clone, Copy)]
pub struct ResultsInput<'a> {
    pub query: &'a str,
    pub app_page: Option<&'a AppPage<'a>>,
    pub library: &'a [ArrowEntry],
    pub phase: SearchPhase,
    pub local: &'a [SearchEntry],
    pub streamed: &'a [SearchEntry],
    pub summary: Option<&'a DiscoverySummary>,
    pub local_error: bool,
    pub pass_failed: bool,
    pub show_self_components: bool,
    pub only_for: Option<&'a str>,
    pub selection: &'a Selection,
    pub sort: SortKey,
}

impl ResultsInput<'_> {
    pub(super) fn has_no_words(&self) -> bool {
        self.query.trim().is_empty()
    }

    pub(super) fn is_asking(&self) -> bool {
        let is_under_way = matches!(
            self.phase,
            SearchPhase::Idle | SearchPhase::Local | SearchPhase::Discovering
        );
        is_under_way && !self.has_no_words() && !self.local_error && !self.pass_failed
    }

    pub(super) fn is_answered_by_all(&self) -> bool {
        let is_whole = !self.is_asking() && !self.pass_failed && !self.local_error;
        let unavailable = self
            .summary
            .map_or(0, |summary| SourceLine::of(summary).unavailable);
        is_whole && unavailable == 0
    }

    pub(super) fn asked(&self) -> AskedFor<'_> {
        AskedFor {
            words: self.query,
            library: self.library,
            only_for: self.only_for,
        }
    }

    pub(super) fn extensions(&self) -> Vec<ArrowEntry> {
        self.app_page
            .map(|page| page.extensions(self.library))
            .unwrap_or_default()
    }
}

#[cfg(test)]
pub(super) mod fixtures {
    use std::sync::LazyLock;

    use super::*;
    use crate::domain::DiscoveryProvider;
    use crate::search::relevance::fixtures::entry;

    static NO_SELECTION: LazyLock<Selection> = LazyLock::new(Selection::default);

    pub(in crate::search::results) fn settled<'a>(query: &'a str) -> ResultsInput<'a> {
        ResultsInput {
            query,
            app_page: None,
            library: &[],
            phase: SearchPhase::Settled,
            local: &[],
            streamed: &[],
            summary: None,
            local_error: false,
            pass_failed: false,
            show_self_components: true,
            only_for: None,
            selection: &NO_SELECTION,
            sort: SortKey::Relevance,
        }
    }

    pub(in crate::search::results) fn held(
        namespace: &str,
        name: &str,
    ) -> SearchEntry {
        SearchEntry {
            installed: true,
            ..entry(namespace, name)
        }
    }

    pub(in crate::search::results) fn network(
        namespace: &str,
        name: &str,
    ) -> SearchEntry {
        SearchEntry {
            provenance: None,
            ..entry(namespace, name)
        }
    }

    pub(in crate::search::results) fn summary(answered: &[bool]) -> DiscoverySummary {
        DiscoverySummary {
            job_id: "j".into(),
            query: "q".into(),
            found: 0,
            verified: 0,
            skipped: 0,
            providers: answered
                .iter()
                .map(|ok| DiscoveryProvider {
                    host: "github.com".into(),
                    ok: *ok,
                    returned: 0,
                    reason: None,
                    retry_after: None,
                })
                .collect(),
        }
    }
}

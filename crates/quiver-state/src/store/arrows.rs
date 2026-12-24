use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use super::answered_read::AnsweredRead;
use super::arrows_state::ArrowsState;
use super::catalog_status::CatalogStatus;
use crate::arrow_details::removal::Removal;
use crate::domain::{ArrowEntry, ArrowState, RuntimeUpdate};
use crate::library::rows::row_named;
use crate::namespace::name_in;
use crate::namespace::{bare_namespace, is_row_of, is_same_arrow};
use crate::observable::Store;
use crate::persistence::ArrowCatalogRecord;

type Refresh = Arc<dyn Fn() + Send + Sync>;

#[derive(Clone)]
pub struct ArrowStore {
    store: Store<ArrowsState>,
    refresh: Arc<Mutex<Refresh>>,
}

impl Default for ArrowStore {
    fn default() -> Self {
        Self {
            store: Store::default(),
            refresh: Arc::new(Mutex::new(Arc::new(|| {}))),
        }
    }
}

impl ArrowStore {
    pub fn store(&self) -> &Store<ArrowsState> {
        &self.store
    }

    pub fn entry(
        &self,
        namespace: &str,
    ) -> Option<ArrowEntry> {
        self.store.read(|s| s.arrows.get(namespace).cloned())
    }

    pub fn row_of_card(
        &self,
        namespace: &str,
    ) -> Option<ArrowEntry> {
        self.row_named(namespace)
            .or_else(|| self.row_in_any_case(namespace))
            .or_else(|| self.row_named(&self.spelling_of_rows(namespace)?))
    }

    fn spelling_of_rows(
        &self,
        bare: &str,
    ) -> Option<String> {
        let rows = self.entries();
        let mut names = rows.iter().map(|row| bare_namespace(&row.namespace));
        names.find(|name| is_same_arrow(name, bare)).map(Into::into)
    }

    fn row_in_any_case(
        &self,
        namespace: &str,
    ) -> Option<ArrowEntry> {
        let same = self.store.read(|s| {
            let mut rows = s.arrows.values();
            rows.find(|row| is_same_arrow(&row.namespace, namespace))
                .cloned()
        });
        self.entry(namespace).or(same)
    }

    pub fn row_named(
        &self,
        namespace: &str,
    ) -> Option<ArrowEntry> {
        let mut versions = self.entries();
        versions.retain(|row| is_row_of(&row.namespace, namespace));
        row_named(&versions, namespace).cloned()
    }

    pub fn live_state(
        &self,
        namespace: &str,
    ) -> Option<ArrowState> {
        self.store.read(|s| s.live_state(namespace))
    }

    pub fn name_of(
        &self,
        namespace: &str,
    ) -> String {
        self.row_named(namespace)
            .map_or_else(|| name_in(namespace).to_owned(), |entry| entry.name)
    }

    pub fn entries(&self) -> Vec<ArrowEntry> {
        self.store.read(|s| s.arrows.values().cloned().collect())
    }

    pub fn with_status(&self) -> (CatalogStatus, Vec<ArrowEntry>) {
        self.store
            .read(|s| (s.catalog, s.arrows.values().cloned().collect()))
    }

    pub fn catalog(&self) -> CatalogStatus {
        self.store.read(|s| s.catalog)
    }

    pub fn is_without(
        &self,
        namespace: &str,
    ) -> bool {
        self.store.read(|s| s.is_without(namespace))
    }

    pub fn set_catalog_error(&self) {
        self.store.update(|s| {
            s.catalog = CatalogStatus::Error;
            s.removals.read_ended(s.reads_begun);
        });
    }

    pub fn set_catalog(
        &self,
        records: &[ArrowCatalogRecord],
    ) {
        self.store.update(|s| s.set_catalog(records));
    }

    pub fn show_rows(
        &self,
        records: &[ArrowCatalogRecord],
    ) {
        self.store.update(|s| s.show_rows(records));
    }

    pub fn apply_runtime_update(
        &self,
        update: RuntimeUpdate,
    ) {
        self.store.update(|s| s.apply_runtime_update(update));
    }

    pub fn seed_initial_state(
        &self,
        update: RuntimeUpdate,
    ) {
        self.store.update(|s| s.seed_initial_state(&update));
    }

    pub fn follow_replacement(
        &self,
        replaced: &str,
        namespace: &str,
    ) {
        self.store
            .update(|s| s.follow_replacement(replaced, namespace));
    }

    pub fn successor(
        &self,
        namespace: &str,
    ) -> Option<String> {
        self.store.read(|s| s.successor(namespace))
    }

    pub fn forget_live_state(&self) {
        self.store.update(|s| s.forget_live_state());
    }

    pub fn reset(&self) {
        self.store.update(ArrowsState::reset);
    }

    pub fn reads_begun(&self) -> u64 {
        self.store.read(|s| s.reads_begun)
    }

    pub fn read_answered_by(
        &self,
        host: &str,
    ) -> Option<u64> {
        self.store.read(|s| {
            let read = s.read_answered.as_ref()?;
            (read.host == host).then_some(read.number)
        })
    }

    pub fn begin_read(&self) -> u64 {
        self.store.update_quiet(|s| {
            s.reads_begun += 1;
            s.reads_begun
        })
    }

    pub fn answer_read(
        &self,
        host: &str,
        number: u64,
    ) {
        let host = host.to_owned();
        self.store.update(|s| {
            s.removals.read_ended(number);
            s.read_answered = Some(AnsweredRead { host, number });
        });
    }

    pub fn is_being_removed(
        &self,
        arrow: &str,
    ) -> bool {
        self.store.read(|s| s.removals.holds(arrow))
    }

    pub fn removals_under_way(&self) -> BTreeMap<String, Removal> {
        self.store.read(|s| s.removals.by_arrow())
    }

    pub fn begin_removal(
        &self,
        arrow: &str,
        removal: Removal,
    ) -> Option<u64> {
        self.store.update(|s| s.begin_removal(arrow, removal))
    }

    pub fn removal_accepted(
        &self,
        number: u64,
    ) {
        self.store.update(|s| s.removal_accepted(number));
    }

    pub fn removal_refused(
        &self,
        number: u64,
    ) {
        self.store.update(|s| s.removals.end(number));
    }

    pub fn forget_removals(&self) {
        self.store.update(|s| s.removals.forget_all());
    }

    pub fn refresh_catalog(&self) {
        let refresh = self
            .refresh
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        refresh();
    }

    pub fn set_catalog_refresh(
        &self,
        refresh: impl Fn() + Send + Sync + 'static,
    ) {
        *self.refresh.lock().unwrap_or_else(PoisonError::into_inner) = Arc::new(refresh);
    }
}

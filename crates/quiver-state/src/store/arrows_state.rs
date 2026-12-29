use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;

use super::answered_read::AnsweredRead;
use super::catalog_status::CatalogStatus;
use super::live_overlay::{patch_overlay, resolve_overlay, to_entry};
use super::removals_under_way::RemovalsUnderWay;
use crate::arrow_details::removal::Removal;
use crate::domain::{ArrowEntry, ArrowState, RuntimeUpdate};
use crate::persistence::ArrowCatalogRecord;

const MAX_PENDING_RUNTIME: usize = 256;

pub struct ArrowsState {
    pub arrows: IndexMap<String, ArrowEntry>,
    pub catalog: CatalogStatus,
    was_read: bool,
    known: HashSet<String>,
    pub(super) reads_begun: u64,
    pub(super) read_answered: Option<AnsweredRead>,
    pub(super) removals: RemovalsUnderWay,
    runtime: IndexMap<String, RuntimeUpdate>,
    live_namespaces: HashSet<String>,
    pending_runtime: IndexMap<String, RuntimeUpdate>,
    successors: HashMap<String, String>,
}

impl Default for ArrowsState {
    fn default() -> Self {
        Self {
            arrows: IndexMap::new(),
            catalog: CatalogStatus::Loading,
            was_read: false,
            known: HashSet::new(),
            reads_begun: 0,
            read_answered: None,
            removals: RemovalsUnderWay::default(),
            runtime: IndexMap::new(),
            live_namespaces: HashSet::new(),
            pending_runtime: IndexMap::new(),
            successors: HashMap::new(),
        }
    }
}

impl ArrowsState {
    pub(super) fn reset(&mut self) {
        self.removals.forget_all();
        *self = Self {
            reads_begun: self.reads_begun,
            removals: std::mem::take(&mut self.removals),
            ..Self::default()
        };
    }

    pub(super) fn follow_replacement(
        &mut self,
        replaced: &str,
        namespace: &str,
    ) {
        self.successors.remove(namespace);
        self.successors
            .insert(replaced.to_string(), namespace.to_string());
        self.live_namespaces.remove(replaced);
        let Some(overlay) = self.runtime.shift_remove(replaced) else {
            return;
        };
        let is_known = self.runtime.contains_key(namespace);
        if is_known || self.pending_runtime.contains_key(namespace) {
            return;
        }
        self.runtime.insert(
            namespace.to_string(),
            RuntimeUpdate {
                namespace: namespace.to_string(),
                ..overlay
            },
        );
    }

    pub(super) fn live_state(
        &self,
        namespace: &str,
    ) -> Option<ArrowState> {
        let row = self.arrows.get(namespace);
        let known = row
            .filter(|entry| !entry.awaits_state)
            .map(|entry| entry.state);
        let pending = self.pending_runtime.get(namespace);
        known.or_else(|| pending.map(|update| update.state))
    }

    pub(super) fn successor(
        &self,
        namespace: &str,
    ) -> Option<String> {
        self.successors.get(namespace).cloned()
    }

    pub(super) fn forget_live_state(&mut self) {
        self.live_namespaces.clear();
        self.removals.forget_all();
    }

    fn adopt_pending(
        &mut self,
        namespace: &str,
    ) {
        if self.arrows.contains_key(namespace) || self.runtime.contains_key(namespace) {
            return;
        }
        let Some(pending) = self.pending_runtime.shift_remove(namespace) else {
            return;
        };
        self.runtime.insert(namespace.to_string(), pending);
        self.live_namespaces.insert(namespace.to_string());
    }

    pub(super) fn show_rows(
        &mut self,
        records: &[ArrowCatalogRecord],
    ) {
        for record in records {
            self.adopt_pending(&record.namespace);
        }
        let row = |record: &ArrowCatalogRecord| {
            let overlay = self.runtime.get(&record.namespace);
            (record.namespace.clone(), to_entry(record, overlay))
        };
        let arrows: IndexMap<String, ArrowEntry> = records.iter().map(row).collect();
        self.runtime
            .retain(|namespace, _| arrows.contains_key(namespace));
        self.live_namespaces
            .retain(|namespace| arrows.contains_key(namespace));
        self.known.extend(arrows.keys().cloned());
        self.arrows = arrows;
        self.removals.follow(&self.arrows);
    }

    pub(super) fn begin_removal(
        &mut self,
        arrow: &str,
        removal: Removal,
    ) -> Option<u64> {
        self.removals.begin(arrow, removal, self.arrows.get(arrow))
    }

    pub(super) fn removal_accepted(
        &mut self,
        number: u64,
    ) {
        self.removals
            .accepted(number, self.reads_begun, &self.arrows);
    }

    pub(super) fn is_without(
        &self,
        namespace: &str,
    ) -> bool {
        let is_known = self.was_read || self.known.contains(namespace);
        is_known && !self.arrows.contains_key(namespace)
    }

    pub(super) fn set_catalog(
        &mut self,
        records: &[ArrowCatalogRecord],
    ) {
        self.show_rows(records);
        self.catalog = CatalogStatus::Ready;
        self.was_read = true;
    }

    fn keep_pending(
        &mut self,
        update: RuntimeUpdate,
    ) {
        self.pending_runtime.shift_remove(&update.namespace);
        if self.pending_runtime.len() >= MAX_PENDING_RUNTIME {
            self.pending_runtime.shift_remove_index(0);
        }
        self.pending_runtime
            .insert(update.namespace.clone(), update);
    }

    fn lay_over(
        &mut self,
        overlay: RuntimeUpdate,
    ) {
        if let Some(entry) = self.arrows.get_mut(&overlay.namespace) {
            patch_overlay(entry, &overlay);
        }
        self.runtime.insert(overlay.namespace.clone(), overlay);
        self.removals.follow(&self.arrows);
    }

    pub(super) fn apply_runtime_update(
        &mut self,
        update: RuntimeUpdate,
    ) {
        let Some(existing) = self.arrows.get(&update.namespace) else {
            self.keep_pending(update);
            return;
        };
        let resolved = resolve_overlay(existing, &update);
        self.removals.note_frame(&update.namespace);
        self.live_namespaces.insert(update.namespace);
        self.lay_over(resolved);
    }

    pub(super) fn seed_initial_state(
        &mut self,
        update: &RuntimeUpdate,
    ) {
        let Some(existing) = self.arrows.get(&update.namespace) else {
            return;
        };
        let tells_of_the_removal = update.state == ArrowState::Uninstalling
            && self.removals.waits_for_a_frame(&update.namespace);
        if self.live_namespaces.contains(&update.namespace) && !tells_of_the_removal {
            return;
        }
        let mut resolved = resolve_overlay(existing, update);
        if existing.state == update.state && update.active_run.is_none() {
            resolved.active_run = existing.active_run.clone();
            resolved.beside_run = existing.beside_run.clone();
        }
        self.lay_over(resolved);
    }
}

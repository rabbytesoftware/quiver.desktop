use std::collections::{BTreeSet, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use super::announced_rows::AnnouncedRows;
use super::host_link::HostLink;
use super::library_keeper::LibraryKeeper;
use super::streams::ListenerDeps;
use crate::arrow_details::release_variables::is_self_arrow;
use crate::core_api::{CoreApi, CoreApiExt};
use crate::domain::{RuntimeUpdate, LOCAL_CONNECTION_ID};
use crate::dto::arrow::{
    to_arrow_catalog_records, to_initial_runtime_updates, ArrowListResponseItemDto,
};
use crate::persistence::entity_stream::{
    subscribe_arrow_stream, ArrowStream, Reseeder, SubscribeArrowStreamOptions,
};
use crate::persistence::{ArrowCatalogRecord, EntityCache};
use crate::queries::keys::arrow_detail_prefix;
use crate::queries::QueryClient;
use crate::store::ArrowStore;
use crate::Error;

const LIBRARY: &str = "/v0/arrow?user_installed=true";

struct Catalog {
    api: Arc<dyn CoreApi>,
    cache: Arc<EntityCache>,
    arrows: ArrowStore,
    queries: Option<QueryClient>,
    generation: Arc<AtomicU64>,
    opened_in: u64,
    connection_id: String,
    link: HostLink,
    keeper: LibraryKeeper,
    announced_rows: Arc<AnnouncedRows>,
    seeded: Mutex<Vec<RuntimeUpdate>>,
    listed: Mutex<Option<BTreeSet<String>>>,
    reseeder: Mutex<Option<Reseeder>>,
    read: AtomicU64,
}

impl Catalog {
    fn is_current(&self) -> bool {
        self.generation.load(Ordering::SeqCst) == self.opened_in
    }

    async fn read(&self) -> crate::Result<Vec<ArrowCatalogRecord>> {
        let pinned = self.api.pin().await;
        if pinned.host != self.connection_id {
            return Err(Error::HostChanged);
        }
        let read = self.arrows.begin_read();
        let items: Vec<ArrowListResponseItemDto> = pinned.api.get(LIBRARY).await?;
        let records = to_arrow_catalog_records(&items, &self.connection_id);
        *self.seeded.lock().unwrap_or_else(PoisonError::into_inner) =
            to_initial_runtime_updates(&items);
        *self.listed.lock().unwrap_or_else(PoisonError::into_inner) = Some(
            records
                .iter()
                .map(|record| record.namespace.clone())
                .collect(),
        );
        self.read.store(read, Ordering::SeqCst);
        Ok(records)
    }

    fn take_seeded(&self) -> Vec<RuntimeUpdate> {
        std::mem::take(&mut *self.seeded.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn take_listed(&self) -> Option<BTreeSet<String>> {
        self.listed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }

    fn is_shown(
        &self,
        row: &str,
    ) -> bool {
        let is_in_library = |from: &String| self.cache.arrow(&self.connection_id, from).is_some();
        let from = self.keeper.switched_from(row).filter(is_in_library);
        from.is_none() || self.arrows.entry(row).is_some()
    }

    fn rows_to_show(&self) -> Vec<ArrowCatalogRecord> {
        let mut rows = self.cache.arrows_for(&self.connection_id);
        rows.retain(|row| self.is_shown(&row.namespace));
        rows
    }

    fn row_changed(&self) {
        if !self.is_current() {
            return;
        }
        self.arrows.show_rows(&self.rows_to_show());
        let rows = self.cache.arrows_for(&self.connection_id);
        self.keeper
            .library_changed(rows.into_iter().map(|row| row.namespace).collect());
    }

    fn was_read(&self) {
        if !self.is_current() {
            return;
        }
        let records = self.rows_to_show();
        self.arrows.set_catalog(&records);
        let visible: HashSet<&str> = records.iter().map(|r| r.namespace.as_str()).collect();
        self.take_seeded()
            .into_iter()
            .filter(|update| visible.contains(update.namespace.as_str()))
            .for_each(|update| self.arrows.seed_initial_state(update));
        if let Some(library) = self.take_listed() {
            self.keeper.library_was_read(library);
        }
        let read = self.read.load(Ordering::SeqCst);
        self.arrows.answer_read(&self.connection_id, read);
    }

    fn seed_failed(&self) {
        if self.is_current() {
            self.arrows.set_catalog_error();
        }
    }

    fn reseed(&self) {
        let reseeder = self.reseeder.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(reseeder) = reseeder.as_ref() {
            reseeder.reseed();
        }
    }

    fn unversioned(&self) {
        self.reseed();
        self.details_are_old();
    }

    fn details_are_old(&self) {
        if let Some(queries) = &self.queries {
            queries.invalidate(&arrow_detail_prefix());
        }
    }

    fn removed(
        &self,
        arrow: &str,
    ) -> Option<String> {
        let next = self.follow_removed(arrow);
        self.details_are_old();
        next
    }

    fn follow_removed(
        &self,
        arrow: &str,
    ) -> Option<String> {
        if self.is_current() && self.arrows.is_being_removed(arrow) {
            self.keeper.removed_here(arrow);
            return None;
        }
        let next = self.keeper.departed(arrow)?;
        self.replaced(arrow, &next);
        Some(next)
    }

    fn reconnected(&self) {
        if !self.is_current() {
            return;
        }
        self.arrows.forget_live_state();
        self.link.connect();
        self.keeper.library_is_unknown();
    }

    fn replaced(
        &self,
        replaced: &str,
        namespace: &str,
    ) {
        if self.is_current() {
            self.arrows.follow_replacement(replaced, namespace);
        }
        if self.connection_id == LOCAL_CONNECTION_ID && is_self_arrow(namespace) {
            self.announced_rows.drop_identity(replaced);
            self.announced_rows.drop_identity(namespace);
        }
    }

    fn options(self: &Arc<Self>) -> SubscribeArrowStreamOptions {
        let (seed, read, changed, failed) =
            (self.clone(), self.clone(), self.clone(), self.clone());
        let (unversioned, reconnected) = (self.clone(), self.clone());
        let removed = self.clone();
        SubscribeArrowStreamOptions {
            connection_id: self.connection_id.clone(),
            seed: Arc::new(move || {
                let catalog = seed.clone();
                Box::pin(async move { catalog.read().await })
            }),
            on_read: Some(Arc::new(move || read.was_read())),
            on_change: Some(Arc::new(move || changed.row_changed())),
            on_seed_error: Some(Arc::new(move |_| failed.seed_failed())),
            on_unversioned_upsert: Some(Arc::new(move |_| unversioned.unversioned())),
            on_reconnect: Some(Arc::new(move || reconnected.reconnected())),
            on_removed: Some(Arc::new(move |arrow| removed.removed(arrow))),
        }
    }
}

pub(super) fn open_catalog(
    deps: &ListenerDeps,
    generation: &Arc<AtomicU64>,
    link: HostLink,
    keeper: LibraryKeeper,
) -> ArrowStream {
    let catalog = Arc::new(Catalog {
        api: deps.api.clone(),
        cache: deps.cache.clone(),
        arrows: deps.arrows.clone(),
        queries: deps.queries.clone(),
        generation: generation.clone(),
        opened_in: generation.load(Ordering::SeqCst),
        connection_id: keeper.host().to_string(),
        link,
        keeper,
        announced_rows: deps.announced_rows.clone(),
        seeded: Mutex::default(),
        listed: Mutex::default(),
        reseeder: Mutex::default(),
        read: AtomicU64::default(),
    });
    let stream = subscribe_arrow_stream(&deps.ws, deps.cache.clone(), catalog.options());
    let reseeder = stream.reseeder();
    *catalog
        .reseeder
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = Some(reseeder.clone());
    deps.arrows.set_catalog_refresh(move || reseeder.reseed());
    stream
}

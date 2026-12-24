use std::collections::{BTreeSet, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use super::host_link::HostLink;
use super::settings_keeper::SettingsKeeper;
use super::streams::ListenerDeps;
use crate::core_api::{CoreApi, CoreApiExt};
use crate::domain::RuntimeUpdate;
use crate::dto::arrow::{
    to_arrow_catalog_records, to_initial_runtime_updates, ArrowListResponseItemDto,
};
use crate::library::merging::{CatalogUpdate, ReplacedRow};
use crate::library::LibraryStore;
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
    library: LibraryStore,
    queries: Option<QueryClient>,
    generation: Arc<AtomicU64>,
    opened_in: u64,
    connection_id: String,
    link: Option<HostLink>,
    keeper: SettingsKeeper,
    seeded: Mutex<Vec<RuntimeUpdate>>,
    listed: Mutex<Option<BTreeSet<String>>>,
    replacements: Mutex<Vec<ReplacedRow>>,
    reseeder: Mutex<Option<Reseeder>>,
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

    fn take_replacements(&self) -> Vec<ReplacedRow> {
        std::mem::take(
            &mut *self
                .replacements
                .lock()
                .unwrap_or_else(PoisonError::into_inner),
        )
    }

    fn update_library(&self) {
        let (status, arrows) = self.arrows.with_status();
        self.library.follow(&CatalogUpdate {
            host: &self.connection_id,
            status,
            arrows: &arrows,
            replaced: &self.take_replacements(),
        });
    }

    fn row_changed(&self) {
        if !self.is_current() {
            return;
        }
        self.arrows
            .show_rows(&self.cache.arrows_for(&self.connection_id));
        self.update_library();
    }

    fn was_read(&self) {
        if !self.is_current() {
            return;
        }
        let records = self.cache.arrows_for(&self.connection_id);
        self.arrows.set_catalog(&records);
        let visible: HashSet<&str> = records.iter().map(|r| r.namespace.as_str()).collect();
        self.take_seeded()
            .into_iter()
            .filter(|update| visible.contains(update.namespace.as_str()))
            .for_each(|update| self.arrows.seed_initial_state(update));
        self.update_library();
        if let Some(library) = self.take_listed() {
            self.keeper.library_was_read(library);
        }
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
        if let Some(queries) = &self.queries {
            queries.invalidate(&arrow_detail_prefix());
        }
    }

    fn reconnected(&self) {
        if !self.is_current() {
            return;
        }
        self.arrows.forget_live_state();
        self.keeper.library_is_unknown();
        if let Some(link) = &self.link {
            link.connect();
        }
    }

    fn replaced(
        &self,
        replaced: &str,
        namespace: &str,
    ) {
        if self.is_current() {
            self.arrows.follow_replacement(replaced, namespace);
            self.replacements
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(ReplacedRow {
                    before: replaced.to_string(),
                    now: namespace.to_string(),
                });
        }
        self.keeper.replaced(replaced, namespace);
    }

    fn options(self: &Arc<Self>) -> SubscribeArrowStreamOptions {
        let (seed, read, changed, failed) =
            (self.clone(), self.clone(), self.clone(), self.clone());
        let (unversioned, reconnected, replaced) = (self.clone(), self.clone(), self.clone());
        let keeper = self.keeper.clone();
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
            on_replaced: Some(Arc::new(move |old, new| replaced.replaced(old, new))),
            on_removed: Some(Arc::new(move |arrow| keeper.removed(arrow))),
        }
    }
}

pub(super) fn open_catalog(
    deps: &ListenerDeps,
    generation: &Arc<AtomicU64>,
    link: Option<HostLink>,
    keeper: SettingsKeeper,
) -> ArrowStream {
    let catalog = Arc::new(Catalog {
        api: deps.api.clone(),
        cache: deps.cache.clone(),
        arrows: deps.arrows.clone(),
        library: deps.library.clone(),
        queries: deps.queries.clone(),
        generation: generation.clone(),
        opened_in: generation.load(Ordering::SeqCst),
        connection_id: keeper.host().to_string(),
        link,
        keeper,
        seeded: Mutex::default(),
        listed: Mutex::default(),
        replacements: Mutex::default(),
        reseeder: Mutex::default(),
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

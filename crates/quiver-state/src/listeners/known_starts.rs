use std::collections::HashSet;
use std::sync::Arc;

use tokio::task::JoinHandle;

use super::library_keeper::LibraryKeeper;
use crate::core_api::CoreApi;
use crate::persistence::{ArrowCatalogRecord, EntityCache, KnownStart};
use crate::queries::arrow::fetch_can_start;
use crate::queries::Host;
use crate::store::ArrowStore;
use crate::{Error, Result};

type Unread = HashSet<(String, String)>;

pub(super) struct KnownStarts {
    pub(super) api: Arc<dyn CoreApi>,
    pub(super) arrows: ArrowStore,
    pub(super) cache: Arc<EntityCache>,
    pub(super) host: Host,
    pub(super) keeper: LibraryKeeper,
}

fn version_of(record: &ArrowCatalogRecord) -> (String, String) {
    (record.namespace.clone(), record.version.clone())
}

impl KnownStarts {
    fn next(
        &self,
        unread: &Unread,
    ) -> Option<ArrowCatalogRecord> {
        let records = self.cache.arrows_for(self.keeper.host()).into_iter();
        records
            .filter(|record| !record.version.is_empty() && record.startable().is_none())
            .find(|record| !unread.contains(&version_of(record)))
    }

    async fn read(
        &self,
        record: &ArrowCatalogRecord,
        platform: &str,
    ) -> Result<bool> {
        let pinned = self.api.pin().await;
        if pinned.host != self.keeper.host() {
            return Err(Error::HostChanged);
        }
        fetch_can_start(pinned.api.as_ref(), &record.namespace, platform).await
    }

    fn keep(
        &self,
        read: &ArrowCatalogRecord,
        can_start: bool,
    ) {
        let host = self.keeper.host();
        let Some(now) = self.cache.arrow(host, &read.namespace) else {
            return;
        };
        self.cache.upsert(ArrowCatalogRecord {
            start: Some(KnownStart {
                version: read.version.clone(),
                can_start,
            }),
            ..now
        });
        let mut rows = self.cache.arrows_for(host);
        rows.retain(|row| self.arrows.entry(&row.namespace).is_some());
        self.arrows.show_rows(&rows);
    }

    async fn read_all(
        &self,
        platform: &str,
        unread: &mut Unread,
    ) {
        while let Some(record) = self.next(unread) {
            match self.read(&record, platform).await {
                Ok(can_start) => self.keep(&record, can_start),
                Err(err) => {
                    let reason = err.without_what_core_said();
                    log::debug!(
                        "{}: whether it starts is unknown: {reason}",
                        record.namespace
                    );
                    unread.insert(version_of(&record));
                }
            }
        }
    }

    async fn follow(self) {
        let mut unread = Unread::new();
        let mut asked_on = self.keeper.connection();
        let mut rows = self.arrows.store().subscribe();
        let mut hosts = self.host.store().subscribe();
        loop {
            let connection = self.keeper.connection();
            if connection != asked_on {
                asked_on = connection;
                unread.clear();
            }
            if let Some(platform) = self.host.platform_of(self.keeper.host()) {
                self.read_all(&platform, &mut unread).await;
            }
            let changed = tokio::select! {
                changed = rows.changed() => changed,
                changed = hosts.changed() => changed,
                () = self.keeper.wait_for_a_connection_after(connection) => Ok(()),
            };
            if changed.is_err() {
                return;
            }
        }
    }

    pub(super) fn open(self) -> JoinHandle<()> {
        tokio::spawn(self.follow())
    }
}

use std::sync::Arc;

use super::changes::Changes;
use super::slow_parts::SlowParts;
use super::wanted::Wanted;
use super::{identity_of, ReadArrow, ReadFailure};
use crate::core_api::CoreApi;
use crate::domain::ConnectionStatus;
use crate::observable::Store;
use crate::queries::arrow::fetch_arrow_detail;
use crate::queries::keys::arrow_detail_key;
use crate::queries::{Host, QueryClient};
use crate::store::{ArrowStore, StatusStore};

#[derive(Clone)]
pub struct ArrowReader {
    pub api: Arc<dyn CoreApi>,
    pub host: Host,
    pub arrows: ArrowStore,
    pub queries: QueryClient,
    pub status: StatusStore,
}

impl ArrowReader {
    pub async fn follow(
        self,
        asked: String,
        read: Store<ReadArrow>,
    ) {
        let mut seen = None;
        let mut changes = self.changes();
        loop {
            let wanted = self.wanted(&asked);
            match &wanted {
                Some(wanted) if seen.as_ref() != Some(wanted) => {
                    let is_read = tokio::select! {
                        () = self.read(wanted, &read) => true,
                        () = self.is_left(&asked, wanted) => false,
                    };
                    seen = is_read.then(|| wanted.clone());
                    if !is_read {
                        continue;
                    }
                }
                Some(_) => {}
                None => seen = None,
            }
            if !changes.next().await {
                return;
            }
        }
    }

    fn changes(&self) -> Changes {
        Changes {
            status: self.status.store().subscribe(),
            host: self.host.store().subscribe(),
            arrows: self.arrows.store().subscribe(),
            queries: self.queries.subscribe(),
        }
    }

    fn wanted(
        &self,
        asked: &str,
    ) -> Option<Wanted> {
        let is_ready = self.status.status() == ConnectionStatus::Ready;
        if !is_ready || asked.is_empty() {
            return None;
        }
        let identity = identity_of(&self.arrows, asked);
        Some(Wanted {
            host: self.host.id(),
            epoch: self.queries.epoch(&arrow_detail_key(&identity)),
            identity,
        })
    }

    async fn is_left(
        &self,
        asked: &str,
        wanted: &Wanted,
    ) {
        let mut changes = self.changes();
        let is_still = |now: Option<Wanted>| now.is_some_and(|now| now.is_same_arrow(wanted));
        while is_still(self.wanted(asked)) {
            if !changes.next().await {
                return std::future::pending().await;
            }
        }
    }

    async fn read(
        &self,
        wanted: &Wanted,
        read: &Store<ReadArrow>,
    ) {
        read.update(|read| read.turn_to(wanted));
        let api = self.api.as_ref();
        match fetch_arrow_detail(api, &wanted.identity).await {
            Ok(detail) => read.update(|read| read.show(detail)),
            Err(err) => {
                let reason = err.without_what_core_said();
                log::warn!("{}: it could not be read: {reason}", wanted.identity);
                return read.update(|read| read.fail(ReadFailure::of(&err)));
            }
        }
        let slow = SlowParts::read(api, &wanted.identity).await;
        read.update(|read| read.add(slow));
    }
}

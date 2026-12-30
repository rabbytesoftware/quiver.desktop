use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::Value;
use tokio::sync::{mpsc, oneshot};

use super::{ChangeFn, Cmd, Reseed, Seeded, SubscribeArrowStreamOptions, ARROW_ENDPOINT, REMOVED};
use crate::persistence::asked_versions::AskedVersions;
use crate::persistence::entity_cache::EntityCache;
use crate::persistence::live_record::{live_record, text};
use crate::persistence::schemas::ArrowCatalogRecord;
use crate::transport::ws_manager::is_reconnect_sentinel;

pub(super) struct StreamInner {
    pub(super) opts: SubscribeArrowStreamOptions,
    pub(super) cache: Arc<EntityCache>,
    pub(super) disposed: AtomicBool,
    pub(super) seed_generation: AtomicU64,
    pub(super) reseed: Mutex<Reseed>,
    pub(super) asked: Mutex<AskedVersions>,
    pub(super) tx: mpsc::UnboundedSender<Cmd>,
    pub(super) runtime: tokio::runtime::Handle,
}

impl StreamInner {
    fn asked(&self) -> MutexGuard<'_, AskedVersions> {
        self.asked.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn is_disposed(&self) -> bool {
        self.disposed.load(Ordering::SeqCst)
    }

    pub(super) fn on_data(
        self: &Arc<Self>,
        data: &Value,
    ) {
        if self.is_disposed() {
            return;
        }
        if is_reconnect_sentinel(data) {
            if let Some(cb) = &self.opts.on_reconnect {
                cb();
            }
            drop(self.run_seed());
            return;
        }
        if data.get("namespace").and_then(Value::as_str).is_some() {
            let _ = self.tx.send(Cmd::Frame(data.clone()));
        }
    }

    pub(super) fn run_seed(&self) -> oneshot::Receiver<()> {
        let generation = self.seed_generation.fetch_add(1, Ordering::SeqCst) + 1;
        let (done, wait) = oneshot::channel();
        let _ = self.tx.send(Cmd::Seed { generation, done });
        wait
    }

    pub(super) fn request_reseed(self: &Arc<Self>) {
        if self.is_disposed() {
            return;
        }
        if self.reseed().is_the_first() {
            self.runtime.spawn(self.clone().seed_until_nobody_asks());
        }
    }

    fn reseed(&self) -> MutexGuard<'_, Reseed> {
        self.reseed.lock().unwrap_or_else(PoisonError::into_inner)
    }

    async fn seed_until_nobody_asks(self: Arc<Self>) {
        loop {
            let _ = self.run_seed().await;
            let is_asked_again = self.reseed().take_the_next();
            if !is_asked_again {
                return;
            }
            if self.is_disposed() {
                return self.reseed().stop();
            }
        }
    }

    pub(super) async fn take(
        &self,
        cmd: Cmd,
    ) {
        match cmd {
            Cmd::Stop => {}
            Cmd::Frame(frame) => self.take_frame(&frame),
            Cmd::Seed { generation, done } => {
                self.take_seed(generation).await;
                let _ = done.send(());
            }
        }
    }

    fn tell(
        &self,
        listener: Option<&ChangeFn>,
    ) {
        if self.is_disposed() {
            return;
        }
        if let Some(tell) = listener {
            tell();
        }
    }

    fn take_frame(
        &self,
        frame: &Value,
    ) {
        if self.is_disposed() {
            return;
        }
        self.apply_frame(frame);
        self.tell(self.opts.on_change.as_ref());
    }

    fn seed_failed(
        &self,
        err: &crate::Error,
    ) {
        let reason = err.without_what_core_said();
        log::error!("entity-stream: seed failed for {ARROW_ENDPOINT}: {reason}");
        if self.is_disposed() {
            return;
        }
        if let Some(tell) = &self.opts.on_seed_error {
            tell(err);
        }
    }

    async fn take_seed(
        &self,
        generation: u64,
    ) {
        match self.apply_seed(generation).await {
            Ok(Seeded::Applied) => self.tell(self.opts.on_read.as_ref()),
            Ok(Seeded::Superseded) => {}
            Err(err) => self.seed_failed(&err),
        }
    }

    fn ask_for_version(
        &self,
        frame: &Value,
        namespace: &str,
    ) {
        let outside_library = frame.get("user_installed").and_then(Value::as_bool) == Some(false);
        if outside_library || text(frame, "version").is_some() {
            return;
        }
        let Some(ask) = &self.opts.on_unversioned_upsert else {
            return;
        };
        if self.asked().should_ask_for(namespace) {
            ask(namespace);
        }
    }

    fn apply_frame(
        &self,
        frame: &Value,
    ) {
        let Some(namespace) = text(frame, "namespace") else {
            return;
        };
        if text(frame, "event").as_deref() == Some(REMOVED) {
            return self.remove(&namespace);
        }
        let connection_id = &self.opts.connection_id;
        let known = self.cache.arrow(connection_id, &namespace);
        let known = known.unwrap_or_else(|| ArrowCatalogRecord {
            connection_id: connection_id.clone(),
            ..ArrowCatalogRecord::default()
        });
        self.ask_for_version(frame, &namespace);
        self.cache.upsert(live_record(frame, &namespace, known));
    }

    fn remove(
        &self,
        namespace: &str,
    ) {
        let connection_id = &self.opts.connection_id;
        let before = self.cache.arrow(connection_id, namespace);
        self.cache.remove(connection_id, namespace);
        let next = self
            .opts
            .on_removed
            .as_ref()
            .and_then(|left| left(namespace));
        if let (Some(before), Some(next)) = (before, next) {
            self.take_over(before, next);
        }
    }

    fn take_over(
        &self,
        before: ArrowCatalogRecord,
        next: String,
    ) {
        let known = self.cache.arrow(&self.opts.connection_id, &next);
        if known.is_some_and(|known| !known.version.is_empty()) {
            return;
        }
        self.cache.upsert(ArrowCatalogRecord {
            namespace: next,
            ..before
        });
    }

    async fn apply_seed(
        &self,
        generation: u64,
    ) -> crate::Result<Seeded> {
        let items = (self.opts.seed)().await?;
        if self.is_disposed() || generation != self.seed_generation.load(Ordering::SeqCst) {
            return Ok(Seeded::Superseded);
        }
        let listed: HashSet<&str> = items.iter().map(|i| i.namespace.as_str()).collect();
        self.asked().note_listed(&listed);
        let connection_id = &self.opts.connection_id;
        for cached in self.cache.arrows_for(connection_id) {
            if !listed.contains(cached.namespace.as_str()) {
                self.cache.remove(connection_id, &cached.namespace);
            }
        }
        for item in items.iter().cloned() {
            let known = self.cache.arrow(connection_id, &item.namespace);
            self.cache.upsert(ArrowCatalogRecord {
                start: known.and_then(|known| known.start),
                ..item
            });
        }
        Ok(Seeded::Applied)
    }
}

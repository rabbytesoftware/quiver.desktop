//! Keeps the [`EntityCache`] in step with the daemon's catalog: a seed (`GET /v0/arrow`) and live
//! frames from the `/v0/arrow` stream, applied strictly in arrival order by one worker.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, Weak};

use futures_util::future::BoxFuture;
use serde_json::Value;
use tokio::sync::{mpsc, oneshot};

use super::entity_cache::EntityCache;
use super::live_record::{live_record, text};
use super::schemas::ArrowCatalogRecord;
use crate::transport::ws_manager::{is_reconnect_sentinel, Subscription, WsManager};

const ARROW_ENDPOINT: &str = "/v0/arrow";
const REMOVED: &str = "removed";

pub type ChangeFn = Arc<dyn Fn() + Send + Sync>;
pub type SeedErrorFn = Arc<dyn Fn(&crate::Error) + Send + Sync>;
pub type UpsertFn = Arc<dyn Fn(&str) + Send + Sync>;
pub type ReplacedFn = Arc<dyn Fn(&str, &str) + Send + Sync>;

pub type SeedFn =
    Arc<dyn Fn() -> BoxFuture<'static, crate::Result<Vec<ArrowCatalogRecord>>> + Send + Sync>;

pub struct SubscribeArrowStreamOptions {
    pub connection_id: String,
    pub seed: SeedFn,
    pub on_change: Option<ChangeFn>,
    pub on_seed_error: Option<SeedErrorFn>,
    /// Called with the namespace of an upsert frame that carries no version -- a row just
    /// registered, or one an update or adoption advanced in place. quiver.core's frames never carry
    /// the resolved ref, so only a re-read of the catalog can supply it.
    pub on_unversioned_upsert: Option<UpsertFn>,
    /// Called when the socket reconnected, before the catalog is re-read: whatever the daemon did
    /// while the stream was down (a swap restarts it) is unknown, so the re-read must be able to
    /// repaint state the live frames had established.
    pub on_reconnect: Option<ChangeFn>,
    pub on_replaced: Option<ReplacedFn>,
    pub on_removed: Option<UpsertFn>,
}

enum Cmd {
    Seed {
        generation: u64,
        done: oneshot::Sender<()>,
    },
    Frame(Value),
    Stop,
}

#[derive(Default)]
struct Reseed {
    pending: bool,
    again: bool,
}

#[derive(Default)]
struct Asked {
    /// Namespaces an unversioned frame asked a re-read for.
    asked_for: HashSet<String>,
    /// Those a re-read then showed are not library rows (dependency-only arrows, which the seed
    /// never lists): asking again for those would re-read forever.
    unlisted: HashSet<String>,
}

struct Inner {
    opts: SubscribeArrowStreamOptions,
    cache: Arc<EntityCache>,
    disposed: AtomicBool,
    seed_generation: AtomicU64,
    reseed: Mutex<Reseed>,
    asked: Mutex<Asked>,
    tx: mpsc::UnboundedSender<Cmd>,
    /// The runtime the stream was opened on. `reseed` is called from the UI thread, which is not a
    /// runtime thread, so it must not reach for the ambient one.
    runtime: tokio::runtime::Handle,
}

/// Dropping it disposes the stream; `reseed` re-reads the whole catalog the way a reconnect does,
/// coalescing a burst of requests into at most one more read.
pub struct ArrowStream {
    inner: Arc<Inner>,
    subscription: Mutex<Option<Subscription>>,
}

pub fn subscribe_arrow_stream(
    ws: &WsManager,
    cache: Arc<EntityCache>,
    opts: SubscribeArrowStreamOptions,
) -> ArrowStream {
    let (tx, rx) = mpsc::unbounded_channel();
    let inner = Arc::new(Inner {
        opts,
        cache,
        disposed: AtomicBool::new(false),
        seed_generation: AtomicU64::new(0),
        reseed: Mutex::default(),
        asked: Mutex::default(),
        tx,
        runtime: tokio::runtime::Handle::current(),
    });
    tokio::spawn(worker(inner.clone(), rx));
    drop(inner.run_seed());
    let for_frames = inner.clone();
    let subscription = ws.subscribe(ARROW_ENDPOINT, move |data| for_frames.on_data(data));
    ArrowStream {
        inner,
        subscription: Mutex::new(Some(subscription)),
    }
}

/// A handle that can ask for a re-read without keeping the stream alive.
#[derive(Clone)]
pub struct Reseeder(Weak<Inner>);

impl Reseeder {
    pub fn reseed(&self) {
        if let Some(inner) = self.0.upgrade() {
            inner.request_reseed();
        }
    }
}

impl ArrowStream {
    pub fn reseeder(&self) -> Reseeder {
        Reseeder(Arc::downgrade(&self.inner))
    }

    pub fn reseed(&self) {
        self.inner.request_reseed();
    }

    pub fn dispose(&self) {
        self.inner.disposed.store(true, Ordering::SeqCst);
        let _ = self.inner.tx.send(Cmd::Stop);
        self.subscription
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
    }
}

impl Drop for ArrowStream {
    fn drop(&mut self) {
        self.dispose();
    }
}

impl Inner {
    fn is_disposed(&self) -> bool {
        self.disposed.load(Ordering::SeqCst)
    }

    fn on_data(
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

    fn run_seed(&self) -> oneshot::Receiver<()> {
        let generation = self.seed_generation.fetch_add(1, Ordering::SeqCst) + 1;
        let (done, wait) = oneshot::channel();
        let _ = self.tx.send(Cmd::Seed { generation, done });
        wait
    }

    fn request_reseed(self: &Arc<Self>) {
        if self.is_disposed() {
            return;
        }
        {
            let mut state = self.reseed.lock().unwrap_or_else(PoisonError::into_inner);
            if state.pending {
                state.again = true;
                return;
            }
            state.pending = true;
        }
        let this = self.clone();
        self.runtime.spawn(async move {
            loop {
                let _ = this.run_seed().await;
                let mut state = this.reseed.lock().unwrap_or_else(PoisonError::into_inner);
                state.pending = false;
                if !state.again || this.is_disposed() {
                    state.again = false;
                    return;
                }
                state.again = false;
                state.pending = true;
            }
        });
    }

    fn changed(&self) {
        if !self.is_disposed() {
            if let Some(cb) = &self.opts.on_change {
                cb();
            }
        }
    }

    fn should_ask_for(
        &self,
        namespace: &str,
    ) -> bool {
        let mut asked = self.asked.lock().unwrap_or_else(PoisonError::into_inner);
        if asked.unlisted.contains(namespace) {
            return false;
        }
        asked.asked_for.insert(namespace.to_string());
        true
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
        if self.should_ask_for(namespace) {
            ask(namespace);
        }
    }

    fn take_replaced(
        &self,
        frame: &Value,
        namespace: &str,
    ) -> Option<ArrowCatalogRecord> {
        let replaced = text(frame, "replaces")?;
        let record = self.cache.arrow(&self.opts.connection_id, &replaced);
        self.cache.remove(&self.opts.connection_id, &replaced);
        if let Some(cb) = &self.opts.on_replaced {
            cb(&replaced, namespace);
        }
        record.map(|record| ArrowCatalogRecord {
            version: String::new(),
            ..record
        })
    }

    fn apply_frame(
        &self,
        frame: &Value,
    ) {
        let connection_id = &self.opts.connection_id;
        let Some(namespace) = text(frame, "namespace") else {
            return;
        };
        if text(frame, "event").as_deref() == Some(REMOVED) {
            self.cache.remove(connection_id, &namespace);
            self.removed(&namespace);
            return;
        }
        let replaced = self.take_replaced(frame, &namespace);
        let known = self
            .cache
            .arrow(connection_id, &namespace)
            .or(replaced)
            .unwrap_or_else(|| ArrowCatalogRecord {
                connection_id: connection_id.clone(),
                ..ArrowCatalogRecord::default()
            });
        self.ask_for_version(frame, &namespace);
        self.cache.upsert(live_record(frame, &namespace, known));
    }

    fn removed(
        &self,
        namespace: &str,
    ) {
        if let Some(cb) = &self.opts.on_removed {
            cb(namespace);
        }
    }

    async fn apply_seed(
        &self,
        generation: u64,
    ) -> crate::Result<()> {
        let items = (self.opts.seed)().await?;
        if self.is_disposed() || generation != self.seed_generation.load(Ordering::SeqCst) {
            return Ok(());
        }
        let fresh: HashSet<&str> = items.iter().map(|i| i.namespace.as_str()).collect();
        {
            let mut asked = self.asked.lock().unwrap_or_else(PoisonError::into_inner);
            let asked_for = std::mem::take(&mut asked.asked_for);
            for namespace in asked_for {
                if !fresh.contains(namespace.as_str()) {
                    asked.unlisted.insert(namespace);
                }
            }
            for namespace in &fresh {
                asked.unlisted.remove(*namespace);
            }
        }
        let connection_id = &self.opts.connection_id;
        for cached in self.cache.arrows_for(connection_id) {
            if !fresh.contains(cached.namespace.as_str()) {
                self.cache.remove(connection_id, &cached.namespace);
            }
        }
        for item in items.iter().cloned() {
            self.cache.upsert(item);
        }
        Ok(())
    }
}

async fn worker(
    inner: Arc<Inner>,
    mut rx: mpsc::UnboundedReceiver<Cmd>,
) {
    while let Some(cmd) = rx.recv().await {
        match cmd {
            Cmd::Stop => return,
            Cmd::Frame(frame) => {
                if !inner.is_disposed() {
                    inner.apply_frame(&frame);
                    inner.changed();
                }
            }
            Cmd::Seed { generation, done } => {
                // A failed seed must NOT poison the queue: it is absorbed here so later frames and
                // reseeds still run. apply_seed errors before mutating the cache, so a failed
                // reseed leaves the cache intact and a later reseed retries.
                match inner.apply_seed(generation).await {
                    Ok(()) => inner.changed(),
                    Err(err) => {
                        log::error!("entity-stream: seed failed for {ARROW_ENDPOINT}: {err}");
                        if !inner.is_disposed() {
                            if let Some(cb) = &inner.opts.on_seed_error {
                                cb(&err);
                            }
                        }
                    }
                }
                let _ = done.send(());
            }
        }
    }
}

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use serde_json::Value;
use tokio::sync::{mpsc, oneshot};

use super::asked_versions::AskedVersions;
use super::entity_cache::EntityCache;
use super::live_record::{live_record, text};
use super::schemas::ArrowCatalogRecord;
pub use super::stream_options::{
    ChangeFn, ReplacedFn, SeedErrorFn, SeedFn, SubscribeArrowStreamOptions, UpsertFn,
};
use crate::transport::ws_manager::{is_reconnect_sentinel, Subscription, WsManager};

const ARROW_ENDPOINT: &str = "/v0/arrow";
const REMOVED: &str = "removed";

enum Cmd {
    Seed {
        generation: u64,
        done: oneshot::Sender<()>,
    },
    Frame(Value),
    Stop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Seeded {
    Applied,
    Superseded,
}

#[derive(Default)]
struct Reseed {
    pending: bool,
    again: bool,
}

struct Inner {
    opts: SubscribeArrowStreamOptions,
    cache: Arc<EntityCache>,
    disposed: AtomicBool,
    seed_generation: AtomicU64,
    reseed: Mutex<Reseed>,
    asked: Mutex<AskedVersions>,
    tx: mpsc::UnboundedSender<Cmd>,
    runtime: tokio::runtime::Handle,
}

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
    fn asked(&self) -> MutexGuard<'_, AskedVersions> {
        self.asked.lock().unwrap_or_else(PoisonError::into_inner)
    }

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
            self.cache.upsert(item);
        }
        Ok(Seeded::Applied)
    }
}

async fn worker(
    inner: Arc<Inner>,
    mut rx: mpsc::UnboundedReceiver<Cmd>,
) {
    while let Some(cmd) = rx.recv().await {
        match cmd {
            Cmd::Stop => return,
            Cmd::Frame(frame) => inner.take_frame(&frame),
            Cmd::Seed { generation, done } => {
                inner.take_seed(generation).await;
                let _ = done.send(());
            }
        }
    }
}

mod arrow_stream;
mod cmd;
mod reseed;
mod reseeder;
mod seeded;
mod stream_inner;

use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Arc, Mutex};

use tokio::sync::mpsc;

use super::entity_cache::EntityCache;
use crate::transport::ws_manager::WsManager;
use cmd::Cmd;
use reseed::Reseed;
use seeded::Seeded;
use stream_inner::StreamInner;

pub use super::stream_options::{
    ChangeFn, ReplacedFn, SeedErrorFn, SeedFn, SubscribeArrowStreamOptions, UpsertFn,
};
pub use arrow_stream::ArrowStream;
pub use reseeder::Reseeder;

const ARROW_ENDPOINT: &str = "/v0/arrow";
const REMOVED: &str = "removed";

pub fn subscribe_arrow_stream(
    ws: &WsManager,
    cache: Arc<EntityCache>,
    opts: SubscribeArrowStreamOptions,
) -> ArrowStream {
    let (tx, rx) = mpsc::unbounded_channel();
    let inner = Arc::new(StreamInner {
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

async fn worker(
    inner: Arc<StreamInner>,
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

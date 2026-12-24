use std::sync::Arc;

use async_trait::async_trait;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use tokio::sync::Mutex;

use crate::manager::status::{Tick, TickSource, Ticks};

struct HandTicks(Arc<Mutex<UnboundedReceiver<Tick>>>);

#[async_trait]
impl Ticks for HandTicks {
    async fn next(&mut self) -> Option<Tick> {
        self.0.lock().await.recv().await
    }
}

pub(in crate::manager) fn hand_ticks() -> (UnboundedSender<Tick>, TickSource) {
    let (sender, ticks) = unbounded_channel();
    let ticks = Arc::new(Mutex::new(ticks));
    let source = move || -> Box<dyn Ticks> { Box::new(HandTicks(Arc::clone(&ticks))) };
    (sender, Arc::new(source))
}

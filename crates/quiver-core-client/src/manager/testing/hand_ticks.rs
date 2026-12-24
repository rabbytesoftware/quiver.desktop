use std::sync::{Arc, Mutex as StdMutex};
use std::time::Duration;

use async_trait::async_trait;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};
use tokio::sync::Mutex;

use super::{Hand, Tick};
use crate::manager::status::{TickSource, Ticks};

#[derive(Clone)]
struct HandTicks {
    ticks: Arc<Mutex<UnboundedReceiver<Tick>>>,
    waits: Arc<StdMutex<Vec<u64>>>,
    last: Tick,
}

#[async_trait]
impl Ticks for HandTicks {
    async fn wait(
        &mut self,
        how_long: Duration,
    ) -> Option<()> {
        self.waits.lock().unwrap().push(how_long.as_secs());
        self.last = self.ticks.lock().await.recv().await?;
        Some(())
    }

    fn begin(
        &mut self,
        _allowed: Duration,
    ) {
        self.last = match self.last {
            Tick::BeforeSleep => Tick::AfterSleep,
            Tick::Usual | Tick::AfterSleep => Tick::Usual,
        };
    }

    fn has_slept(&self) -> bool {
        self.last == Tick::AfterSleep
    }
}

pub(in crate::manager) fn hand_ticks() -> (Hand, TickSource) {
    let (sender, ticks) = unbounded_channel();
    let hand = Hand {
        ticks: sender,
        waits: Arc::default(),
    };
    let ticks = HandTicks {
        ticks: Arc::new(Mutex::new(ticks)),
        waits: Arc::clone(&hand.waits),
        last: Tick::Usual,
    };
    (hand, Arc::new(move || Box::new(ticks.clone())))
}

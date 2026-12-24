mod clock;
mod hints;
mod said;
mod standing;
mod status_keeper;
mod ticks;
mod watch;
mod watched_transport;

use std::sync::{Arc, Mutex, PoisonError};

use tokio::task::JoinSet;

use super::Sight;
use crate::self_announce::SelfAnnounce;
use crate::transport::Transport;
use crate::types::{CoreStatus, EventSink};
use crate::Error;
pub(super) use clock::of_the_clock;
use hints::Hints;
use status_keeper::StatusKeeper;
pub(super) use ticks::{TickSource, Ticks};
use watch::Watch;
use watched_transport::WatchedTransport;

pub(super) struct Status {
    keeper: Arc<StatusKeeper>,
    hints: Arc<Hints>,
    ticks: TickSource,
    sight: Sight,
    watch: Mutex<JoinSet<()>>,
}

impl Status {
    pub fn new(
        events: Arc<dyn EventSink>,
        ticks: TickSource,
        sight: Sight,
    ) -> Self {
        Self {
            keeper: Arc::new(StatusKeeper::new(events)),
            hints: Arc::default(),
            ticks,
            sight,
            watch: Mutex::default(),
        }
    }

    pub fn current(&self) -> CoreStatus {
        self.keeper.status()
    }

    pub fn settled(&self) -> CoreStatus {
        self.keeper.settled()
    }

    pub fn reason(&self) -> Option<Error> {
        self.keeper.reason()
    }

    pub fn window_shown(&self) {
        self.hints.shown();
    }

    pub fn computer_woke(&self) {
        self.hints.woke();
    }

    pub fn begin(&self) -> u64 {
        let turn = self.keeper.next_turn();
        self.keeper.say(turn, CoreStatus::Starting, None);
        turn
    }

    pub fn follow(
        &self,
        turn: u64,
        status: CoreStatus,
        transport: Arc<dyn Transport>,
        announce: Option<Arc<dyn SelfAnnounce>>,
    ) {
        if !self.keeper.say(turn, status, None) {
            return;
        }
        let watch = Watch {
            transport,
            announce,
            keeper: Arc::clone(&self.keeper),
            turn,
            hints: Arc::clone(&self.hints),
            ticks: Arc::clone(&self.ticks),
            sight: Arc::clone(&self.sight),
        };
        let mut only = JoinSet::new();
        only.spawn(watch.follow(status));
        self.replace_watch(only);
    }

    pub fn end(&self) {
        self.keeper.next_turn();
        self.replace_watch(JoinSet::new());
    }

    fn replace_watch(
        &self,
        watch: JoinSet<()>,
    ) {
        *self.watch.lock().unwrap_or_else(PoisonError::into_inner) = watch;
    }

    pub fn watched(
        &self,
        inner: Arc<dyn Transport>,
    ) -> Arc<dyn Transport> {
        Arc::new(WatchedTransport {
            inner,
            keeper: Arc::clone(&self.keeper),
            hints: Arc::clone(&self.hints),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manager::testing::{hand_ticks, RecordingEvents, Scripted};

    fn watches(status: &Status) -> usize {
        status.watch.lock().unwrap().len()
    }

    #[tokio::test]
    async fn nothing_is_told_or_watched_after_the_end() {
        let events = Arc::new(RecordingEvents::default());
        let (_ticks, source) = hand_ticks();
        let status = Status::new(events.clone(), source, Arc::new(|| true));
        let core: Arc<dyn Transport> = Arc::new(Scripted::answering(&[]));
        let turn = status.begin();
        status.follow(turn, CoreStatus::Ready, Arc::clone(&core), None);
        assert_eq!(watches(&status), 1);
        status.end();
        status.follow(turn, CoreStatus::Disconnected, core, None);
        assert_eq!(watches(&status), 0);
        assert_eq!(events.told(), ["Starting", "Ready"]);
    }
}

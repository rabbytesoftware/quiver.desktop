mod clock;
mod hints;
mod said;
mod standing;
mod status_keeper;
mod ticks;
mod watch;
mod watched_transport;

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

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
    hints: Mutex<Arc<Hints>>,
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
            hints: Mutex::default(),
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
        self.hints().shown();
    }

    pub fn window_focused(&self) {
        if self.current() == CoreStatus::Ready {
            return self.window_shown();
        }
        self.hints().doubt();
    }

    pub fn computer_woke(&self) {
        self.hints().woke();
    }

    fn lock_hints(&self) -> MutexGuard<'_, Arc<Hints>> {
        self.hints.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn hints(&self) -> Arc<Hints> {
        Arc::clone(&self.lock_hints())
    }

    pub fn begin(&self) -> u64 {
        let turn = self.keeper.next_turn();
        *self.lock_hints() = Arc::default();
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
            hints: self.hints(),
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
            hints: self.hints(),
        })
    }
}

#[cfg(test)]
mod tests {
    use futures_util::FutureExt as _;

    use super::*;
    use crate::manager::testing::{hand_ticks, RecordingEvents, Scripted, Tick};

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

    async fn watch_ends(status: &Status) {
        let mut watch = std::mem::take(&mut *status.watch.lock().unwrap());
        watch.join_next().await.unwrap().unwrap();
    }

    #[tokio::test]
    async fn only_a_wake_since_the_switch_began_pardons_misses() {
        let events = Arc::new(RecordingEvents::default());
        let (hand, source) = hand_ticks();
        let status = Status::new(events.clone(), source, Arc::new(|| true));

        status.computer_woke();
        let turn = status.begin();
        let core = Arc::new(Scripted::answering(&[false, false]));
        status.follow(turn, CoreStatus::Ready, core, None);
        hand.tick(&[Tick::Usual; 2]);
        let told = events.told_all(3).await;
        assert_eq!(told, ["Starting", "Ready", "Disconnected"]);

        let turn = status.begin();
        status.computer_woke();
        let core = Arc::new(Scripted::answering(&[false, false, false]));
        status.follow(turn, CoreStatus::Ready, core.clone(), None);
        core.asked.notified().await;
        hand.tick(&[Tick::Usual; 2]);
        drop(hand);
        watch_ends(&status).await;
        assert_eq!(core.left(), 0);
        assert_eq!(events.told()[3..], ["Starting", "Ready"]);
    }

    #[test]
    fn a_window_in_sight_that_gets_the_focus_asks_only_while_the_connection_is_lost() {
        for (now, asks) in [(CoreStatus::Ready, false), (CoreStatus::Disconnected, true)] {
            let (_hand, source) = hand_ticks();
            let status = Status::new(Arc::<RecordingEvents>::default(), source, Arc::new(|| true));
            status.keeper.say(status.begin(), now, None);
            let has_come = || status.hints().come().now_or_never().is_some();
            status.window_shown();
            assert!(!has_come());
            status.window_focused();
            assert_eq!(has_come(), asks, "{now:?}");
        }
    }
}

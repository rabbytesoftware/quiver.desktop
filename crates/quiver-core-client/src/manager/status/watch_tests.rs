use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use tokio::task::JoinHandle;

use super::*;
use crate::manager::status::Tick;
use crate::manager::testing::{hand_ticks, Announcing, RecordingEvents, Scripted};

struct Watched {
    events: Arc<RecordingEvents>,
    keeper: Arc<StatusKeeper>,
    core: Arc<Scripted>,
    doubt: Arc<Notify>,
    ticks: UnboundedSender<Tick>,
    announced: UnboundedReceiver<Arc<dyn Transport>>,
    watch: JoinHandle<()>,
}

impl Watched {
    fn after(
        status: CoreStatus,
        answers: &[bool],
    ) -> Self {
        let events = Arc::new(RecordingEvents::default());
        let keeper = Arc::new(StatusKeeper::new(events.clone()));
        let turn = keeper.next_turn();
        keeper.say(turn, CoreStatus::Starting);
        keeper.say(turn, status);
        let core = Arc::new(Scripted::answering(answers));
        let doubt = Arc::<Notify>::default();
        let (ticks, source) = hand_ticks();
        let (announce, announced) = unbounded_channel();
        let watch = Watch {
            transport: core.clone(),
            announce: Some(Arc::new(Announcing(announce))),
            keeper: Arc::clone(&keeper),
            turn,
            doubt: Arc::clone(&doubt),
            ticks: source,
        };
        Self {
            watch: tokio::spawn(watch.follow(status)),
            events,
            keeper,
            core,
            doubt,
            ticks,
            announced,
        }
    }

    fn tick(
        &self,
        times: usize,
    ) {
        (0..times).for_each(|_| self.ticks.send(Tick::Usual).unwrap());
    }

    async fn told_until_the_ticks_end(self) -> (Vec<String>, usize) {
        drop(self.ticks);
        self.watch.await.unwrap();
        (self.events.told(), self.core.left())
    }
}

#[tokio::test]
async fn the_status_follows_a_core_that_goes_and_comes_back() {
    use CoreStatus::{Disconnected, Ready};
    for (status, ticks, answers, wanted) in [
        (
            Ready,
            5,
            [true].as_slice(),
            ["Starting", "Ready"].as_slice(),
        ),
        (Ready, 5 + 1, &[false, true], &["Starting", "Ready"]),
        (
            Ready,
            5 + 1,
            &[false, false],
            &["Starting", "Ready", "Disconnected"],
        ),
        (
            Ready,
            5 + 1 + 1,
            &[false, false, true],
            &["Starting", "Ready", "Disconnected", "Ready"],
        ),
        (
            Disconnected,
            1,
            &[true],
            &["Starting", "Disconnected", "Ready"],
        ),
        (
            Disconnected,
            1 + 2 + 4,
            &[false, false, false],
            &["Starting", "Disconnected"],
        ),
    ] {
        let watched = Watched::after(status, answers);
        watched.tick(ticks);
        let (told, left) = watched.told_until_the_ticks_end().await;
        assert_eq!(told, wanted);
        assert_eq!(left, 0);
    }
}

#[tokio::test]
async fn a_core_that_comes_back_is_told_of_quiver_again() {
    let mut watched = Watched::after(CoreStatus::Disconnected, &[true, true]);
    watched.tick(1 + 5);
    let announced = watched.announced.recv().await.unwrap();
    let core: Arc<dyn Transport> = watched.core.clone();
    assert!(Arc::ptr_eq(&announced, &core));
    drop(watched.ticks);
    watched.watch.await.unwrap();
    assert!(watched.announced.recv().await.is_none());
}

#[tokio::test]
async fn a_request_that_says_otherwise_is_followed_without_a_tick() {
    let watched = Watched::after(CoreStatus::Disconnected, &[true]);
    watched.doubt.notify_one();
    let told = watched.events.told_all(3).await;
    assert_eq!(told, ["Starting", "Disconnected", "Ready"]);
}

#[tokio::test]
async fn requests_that_fail_together_are_one_miss() {
    let watched = Watched::after(CoreStatus::Ready, &[false, false]);
    watched.doubt.notify_one();
    watched.core.asked.notified().await;
    watched.doubt.notify_one();
    watched.tick(1);
    watched.core.asked.notified().await;
    assert!(watched.doubt.notified().now_or_never().is_none());
    let (told, left) = watched.told_until_the_ticks_end().await;
    assert_eq!((told.len(), left), (3, 0));
}

#[tokio::test]
async fn a_watch_whose_turn_is_over_says_nothing_and_ends() {
    let watched = Watched::after(CoreStatus::Disconnected, &[true]);
    watched.keeper.next_turn();
    watched.tick(1);
    watched.watch.await.unwrap();
    assert_eq!(watched.events.told(), ["Starting", "Disconnected"]);
}

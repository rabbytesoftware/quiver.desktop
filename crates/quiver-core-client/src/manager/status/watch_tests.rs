use futures_util::FutureExt as _;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};
use tokio::task::JoinHandle;

use super::*;
use crate::manager::testing::{hand_ticks, Announcing, Hand, RecordingEvents, Scripted, Tick};

struct Watched {
    events: Arc<RecordingEvents>,
    keeper: Arc<StatusKeeper>,
    core: Arc<Scripted>,
    hints: Arc<Hints>,
    hand: Hand,
    announced: UnboundedReceiver<Arc<dyn Transport>>,
    watch: JoinHandle<()>,
}

impl Watched {
    fn after(
        status: CoreStatus,
        answers: &[bool],
    ) -> Self {
        Self::seen_or_not(status, answers, true)
    }

    fn out_of_sight(answers: &[bool]) -> Self {
        Self::seen_or_not(CoreStatus::Ready, answers, false)
    }

    fn seen_or_not(
        status: CoreStatus,
        answers: &[bool],
        is_seen: bool,
    ) -> Self {
        let events = Arc::new(RecordingEvents::default());
        let keeper = Arc::new(StatusKeeper::new(events.clone()));
        let turn = keeper.next_turn();
        keeper.say(turn, CoreStatus::Starting, None);
        keeper.say(turn, status, None);
        let core = Arc::new(Scripted::answering(answers));
        let hints = Arc::<Hints>::default();
        let (hand, source) = hand_ticks();
        let (announce, announced) = unbounded_channel();
        let watch = Watch {
            transport: core.clone(),
            announce: Some(Arc::new(Announcing(announce))),
            keeper: Arc::clone(&keeper),
            turn,
            hints: Arc::clone(&hints),
            ticks: source,
            sight: Arc::new(move || is_seen),
        };
        Self {
            watch: tokio::spawn(watch.follow(status)),
            events,
            keeper,
            core,
            hints,
            hand,
            announced,
        }
    }

    async fn told_until_the_ticks_end(self) -> (Vec<String>, Vec<u64>) {
        drop(self.hand.ticks);
        self.watch.await.unwrap();
        assert_eq!(self.core.left(), 0);
        let waits = self.hand.waits.lock().unwrap().clone();
        (self.events.told(), waits)
    }
}

#[tokio::test]
async fn the_status_follows_a_core_that_goes_and_comes_back() {
    use CoreStatus::{Disconnected, Ready};
    for (status, answers, wanted, waits) in [
        (
            Ready,
            [true].as_slice(),
            ["Starting", "Ready"].as_slice(),
            [15, 15].as_slice(),
        ),
        (Ready, &[false, true], &["Starting", "Ready"], &[15, 3, 15]),
        (
            Ready,
            &[false, false, true],
            &["Starting", "Ready", "Disconnected", "Ready"],
            &[15, 3, 3, 15],
        ),
        (
            Disconnected,
            &[false, false, false],
            &["Starting", "Disconnected", "Disconnected"],
            &[3, 6, 12, 24],
        ),
    ] {
        let watched = Watched::after(status, answers);
        watched.hand.tick(&vec![Tick::Usual; answers.len()]);
        let (told, waited) = watched.told_until_the_ticks_end().await;
        assert_eq!(told, wanted);
        assert_eq!(waited, waits);
    }
}

#[tokio::test]
async fn a_computer_that_slept_before_or_during_a_look_has_time_to_find_its_network() {
    for first in [Tick::AfterSleep, Tick::BeforeSleep] {
        let watched = Watched::after(CoreStatus::Ready, &[false, false, false, true]);
        watched
            .hand
            .tick(&[first, Tick::Usual, Tick::Usual, Tick::Usual]);
        let (told, waits) = watched.told_until_the_ticks_end().await;
        assert_eq!(told, ["Starting", "Ready"], "{first:?}");
        assert_eq!(waits, [15, 3, 3, 3, 15]);
    }
}

#[tokio::test]
async fn a_computer_that_says_it_woke_is_looked_after_at_once_and_pardoned() {
    let watched = Watched::after(CoreStatus::Ready, &[false, false, false, true]);
    watched.hints.woke();
    watched.core.asked.notified().await;
    watched.hand.tick(&[Tick::Usual; 3]);
    let (told, waits) = watched.told_until_the_ticks_end().await;
    assert_eq!(told, ["Starting", "Ready"]);
    assert_eq!(waits.last(), Some(&15));
}

#[tokio::test]
async fn a_core_that_died_is_lost_even_if_every_tick_is_late() {
    let watched = Watched::after(CoreStatus::Ready, &[false; 4]);
    watched.hand.tick(&[Tick::AfterSleep; 4]);
    let (told, _) = watched.told_until_the_ticks_end().await;
    assert_eq!(told, ["Starting", "Ready", "Disconnected"]);
}

#[tokio::test]
async fn out_of_sight_a_minute_passes_between_two_looks() {
    let watched = Watched::out_of_sight(&[true]);
    watched.hand.tick(&[Tick::Usual]);
    let (_, waits) = watched.told_until_the_ticks_end().await;
    assert_eq!(waits, [60, 60]);
}

#[tokio::test]
async fn a_core_that_comes_back_is_told_of_quiver_again() {
    let mut watched = Watched::after(CoreStatus::Disconnected, &[true, true]);
    watched.hand.tick(&[Tick::Usual; 2]);
    let announced = watched.announced.recv().await.unwrap();
    let core: Arc<dyn Transport> = watched.core.clone();
    assert!(Arc::ptr_eq(&announced, &core));
    drop(watched.hand);
    watched.watch.await.unwrap();
    assert!(watched.announced.recv().await.is_none());
}

#[tokio::test]
async fn a_request_that_says_otherwise_is_followed_without_a_tick() {
    let watched = Watched::after(CoreStatus::Disconnected, &[true]);
    watched.hints.doubt();
    let told = watched.events.told_all(3).await;
    assert_eq!(told, ["Starting", "Disconnected", "Ready"]);
}

#[tokio::test]
async fn requests_that_fail_together_are_one_miss() {
    let watched = Watched::after(CoreStatus::Ready, &[false, false]);
    watched.hints.doubt();
    watched.core.asked.notified().await;
    watched.hints.doubt();
    watched.hand.tick(&[Tick::Usual]);
    watched.core.asked.notified().await;
    assert!(watched.hints.come().now_or_never().is_none());
    let (told, _) = watched.told_until_the_ticks_end().await;
    assert_eq!(told, ["Starting", "Ready", "Disconnected"]);
}

#[tokio::test]
async fn a_watch_whose_turn_is_over_says_nothing_and_ends() {
    let watched = Watched::after(CoreStatus::Disconnected, &[true]);
    watched.keeper.next_turn();
    watched.hand.tick(&[Tick::Usual]);
    watched.watch.await.unwrap();
    assert_eq!(watched.events.told(), ["Starting", "Disconnected"]);
}

use std::future::{ready, Future};
use std::pin::{pin, Pin};
use std::sync::Arc;

use tokio::task::yield_now;
use tokio::time::{advance, Instant};

use super::*;
use crate::local::sidecar::testing::{Computer, Socket};

async fn with_our_core() -> (Arc<Computer>, SidecarManager) {
    let computer = Arc::new(Computer::without_a_core());
    let sidecar = computer.sidecar();
    sidecar.ensure_running().await.unwrap();
    (computer, sidecar)
}

fn starts_anew(
    computer: &Computer,
    sidecar: &SidecarManager,
) {
    let core = HeldCore::just_started(Box::new(computer.ours()));
    sidecar.own.put(core);
}

async fn still_waits<T: std::fmt::Debug>(starting: &mut Pin<&mut impl Future<Output = T>>) {
    tokio::select! {
        biased;
        ended = starting => panic!("{ended:?}"),
        () = ready(()) => {}
    }
}

async fn pass(seconds: u32) {
    for _ in 0..seconds {
        advance(SECOND).await;
        for _ in 0..TURNS {
            yield_now().await;
        }
    }
}

const SECOND: Duration = Duration::from_secs(1);
const TURNS: usize = 8;

#[tokio::test(start_paused = true)]
async fn no_core_is_started_before_ours_has_ended_however_long_it_is_silent() {
    let (computer, sidecar) = with_our_core().await;
    let first = computer.ours();
    sidecar.reap().await;
    computer.now(Socket::Refuses);
    let mut starting = pin!(sidecar.ensure_running());
    for _ in 0..5 {
        still_waits(&mut starting).await;
        advance(11 * SECOND).await;
    }
    still_waits(&mut starting).await;
    assert_eq!(computer.counted(), [1, 1]);

    computer.ours_ends();

    starting.await.unwrap();
    assert_eq!((computer.counted(), first.kills()), ([2, 1], 0));
}

#[tokio::test(start_paused = true)]
async fn a_core_that_does_not_end_is_killed_a_minute_after_it_was_asked() {
    let (computer, sidecar) = with_our_core().await;
    let first = computer.ours();
    sidecar.reap().await;
    computer.now(Socket::Silent);
    {
        let mut dropped = pin!(sidecar.ensure_running());
        still_waits(&mut dropped).await;
        advance(40 * SECOND).await;
        still_waits(&mut dropped).await;
    }
    let mut starting = pin!(sidecar.ensure_running());
    advance(19 * SECOND).await;
    still_waits(&mut starting).await;
    assert_eq!(first.kills(), 0);

    advance(2 * SECOND).await;

    starting.await.unwrap();
    assert_eq!((computer.counted(), first.kills()), ([2, 1], 1));
}

#[tokio::test(start_paused = true)]
async fn a_core_of_somebody_else_is_adopted_when_ours_has_ended_and_is_never_asked_to_stop() {
    let (computer, sidecar) = with_our_core().await;
    let ours = computer.ours();
    sidecar.reap().await;
    let mut starting = pin!(sidecar.ensure_running());
    still_waits(&mut starting).await;
    advance(30 * SECOND).await;
    still_waits(&mut starting).await;

    computer.ours_ends();

    starting.await.unwrap();
    sidecar.reap().await;
    assert_eq!((computer.counted(), ours.kills()), ([1, 1], 0));
}

#[tokio::test(start_paused = true)]
async fn after_a_crash_of_ours_nobody_else_is_asked_to_stop() {
    for comes_back_first in [true, false] {
        let (computer, sidecar) = with_our_core().await;
        computer.ours_ends();
        if comes_back_first {
            sidecar.ensure_running().await.unwrap();
        }
        sidecar.reap().await;
        assert_eq!(computer.counted(), [1, 0], "{comes_back_first}");
    }
}

#[tokio::test(start_paused = true)]
async fn our_core_is_asked_to_stop_once() {
    let (computer, sidecar) = with_our_core().await;
    for _ in 0..2 {
        sidecar.reap().await;
    }
    assert_eq!((computer.counted(), computer.ours().kills()), ([1, 1], 0));
}

#[tokio::test(start_paused = true)]
async fn our_core_is_not_replaced_because_it_is_slow_once() {
    let (computer, sidecar) = with_our_core().await;
    computer.now(Socket::Silent);
    let mut starting = pin!(sidecar.ensure_running());
    still_waits(&mut starting).await;
    advance(5 * SECOND).await;
    still_waits(&mut starting).await;

    computer.now(Socket::Answers);

    starting.await.unwrap();
    assert_eq!((computer.counted(), computer.ours().kills()), ([1, 0], 0));
}

#[tokio::test(start_paused = true)]
async fn our_core_is_replaced_when_it_hangs() {
    let (computer, sidecar) = with_our_core().await;
    let first = computer.ours();
    computer.now(Socket::Silent);
    sidecar.ensure_running().await.unwrap();
    assert_eq!((computer.counted(), first.kills()), ([2, 0], 1));
}

#[tokio::test(start_paused = true)]
async fn a_core_that_refuses_is_closing_and_is_neither_asked_nor_killed_nor_doubled() {
    let (computer, sidecar) = with_our_core().await;
    let first = computer.ours();
    computer.now(Socket::Refuses);
    let mut starting = pin!(sidecar.ensure_running());
    still_waits(&mut starting).await;
    advance(54 * SECOND).await;
    computer.now(Socket::Answers);
    still_waits(&mut starting).await;
    assert_eq!((computer.counted(), first.kills()), ([1, 0], 0));

    computer.ours_ends();
    computer.now(Socket::Refuses);

    starting.await.unwrap();
    assert_eq!((computer.counted(), first.kills()), ([2, 0], 0));
}

#[tokio::test(start_paused = true)]
async fn a_core_that_took_no_request_is_asked_again_when_it_is_wanted_back() {
    let (computer, sidecar) = with_our_core().await;
    let first = computer.ours();
    computer.now(Socket::Silent);
    sidecar.reap().await;
    assert_eq!((computer.counted(), first.kills()), ([1, 1], 0));
    computer.now(Socket::Answers);
    let mut starting = pin!(sidecar.ensure_running());
    still_waits(&mut starting).await;
    advance(50 * SECOND).await;
    still_waits(&mut starting).await;
    assert_eq!(computer.counted(), [1, 2]);

    computer.ours_ends();
    computer.now(Socket::Refuses);

    starting.await.unwrap();
    assert_eq!((computer.counted(), first.kills()), ([2, 2], 0));
}

#[tokio::test(start_paused = true)]
async fn a_core_that_hangs_while_it_should_stop_is_replaced_after_a_minute() {
    let (computer, sidecar) = with_our_core().await;
    let first = computer.ours();
    computer.now(Socket::Silent);
    let asked = Instant::now();
    sidecar.reap().await;
    sidecar.ensure_running().await.unwrap();
    let waited = asked.elapsed();
    assert!(waited >= 60 * SECOND, "{waited:?}");
    assert_eq!((computer.counted()[0], first.kills()), (2, 1));
}

#[tokio::test(start_paused = true)]
async fn a_core_nobody_wants_any_more_is_asked_as_soon_as_it_opens_its_socket() {
    let (computer, sidecar) = with_our_core().await;
    starts_anew(&computer, &sidecar);
    computer.now(Socket::Refuses);
    sidecar.reap().await;
    pass(3).await;
    computer.now(Socket::Answers);
    let [_, before] = computer.counted();
    pass(3).await;
    assert_eq!(
        (computer.counted(), computer.ours().kills()),
        ([1, before + 1], 0)
    );
}

#[tokio::test(start_paused = true)]
async fn a_core_that_hangs_and_is_not_wanted_back_is_killed_after_a_minute() {
    let (computer, sidecar) = with_our_core().await;
    computer.now(Socket::Silent);
    sidecar.reap().await;
    pass(50).await;
    assert_eq!(computer.ours().kills(), 0);
    pass(20).await;
    assert_eq!(computer.ours().kills(), 1);
}

#[tokio::test(start_paused = true)]
async fn quitting_kills_only_a_core_that_hangs_for_ten_seconds() {
    for (socket, seconds, kills) in [(Socket::Refuses, 0, 0), (Socket::Silent, 10, 1)] {
        let (computer, sidecar) = with_our_core().await;
        let begun = Instant::now();
        computer.now(socket);
        sidecar.quit().await;
        assert_eq!(begun.elapsed().as_secs(), seconds);
        assert_eq!(computer.ours().kills(), kills);
    }
}

#[tokio::test(start_paused = true)]
async fn quitting_leaves_a_core_that_never_opened_its_socket() {
    let (computer, sidecar) = with_our_core().await;
    let begun = Instant::now();
    starts_anew(&computer, &sidecar);
    computer.now(Socket::Refuses);
    sidecar.quit().await;
    assert_eq!(
        (begun.elapsed().as_secs(), computer.ours().kills()),
        (10, 0)
    );
}

#[tokio::test(start_paused = true)]
async fn a_core_that_has_not_answered_yet_is_asked_until_it_can_take_it() {
    let (computer, sidecar) = with_our_core().await;
    starts_anew(&computer, &sidecar);
    computer.now(Socket::Refuses);
    let mut quitting = pin!(sidecar.quit());
    still_waits(&mut quitting).await;
    advance(3 * SECOND).await;
    still_waits(&mut quitting).await;

    computer.now(Socket::Answers);

    quitting.await;
    assert_eq!(computer.ours().kills(), 0);
}

#[tokio::test(start_paused = true)]
async fn quitting_never_kills_a_core_that_took_the_request() {
    let (computer, sidecar) = with_our_core().await;
    let begun = Instant::now();
    sidecar.reap().await;
    computer.now(Socket::Silent);
    for _ in 0..2 {
        sidecar.quit().await;
    }
    assert_eq!(begun.elapsed(), Duration::ZERO);
    assert_eq!((computer.counted(), computer.ours().kills()), ([1, 1], 0));
}

#[tokio::test(start_paused = true)]
async fn quitting_leaves_the_request_with_a_core_that_migrates() {
    let (computer, sidecar) = with_our_core().await;
    starts_anew(&computer, &sidecar);
    computer.now(Socket::Silent);
    let begun = Instant::now();
    for _ in 0..2 {
        sidecar.quit().await;
    }
    let (answers_within, takes_within) = (2, 3);
    assert_eq!(begun.elapsed().as_secs(), answers_within + takes_within);
    assert_eq!((computer.counted(), computer.ours().kills()), ([1, 1], 0));
}

#[tokio::test(start_paused = true)]
async fn a_core_that_migrates_is_replaced_only_after_a_whole_minute() {
    let (computer, sidecar) = with_our_core().await;
    let first = computer.ours();
    starts_anew(&computer, &sidecar);
    computer.now(Socket::Silent);
    let mut starting = pin!(sidecar.ensure_running());
    let asked = computer.is_asked_to_stop();
    tokio::select! {
        biased;
        ended = &mut starting => panic!("{ended:?}"),
        () = asked => {}
    }
    let since = Instant::now();
    assert_eq!(first.kills(), 0);

    starting.await.unwrap();

    let waited = since.elapsed();
    assert!(waited >= 60 * SECOND, "{waited:?}");
    assert_eq!((computer.counted(), first.kills()), ([2, 1], 1));
}

#[tokio::test(start_paused = true)]
async fn a_core_that_serves_after_its_migration_is_kept() {
    let (computer, sidecar) = with_our_core().await;
    starts_anew(&computer, &sidecar);
    computer.now(Socket::Silent);
    let mut starting = pin!(sidecar.ensure_running());
    still_waits(&mut starting).await;
    advance(20 * SECOND).await;
    still_waits(&mut starting).await;

    computer.now(Socket::Answers);

    starting.await.unwrap();
    assert_eq!((computer.counted(), computer.ours().kills()), ([1, 0], 0));
}

#[tokio::test(start_paused = true)]
async fn what_anybody_hears_from_the_core_tells_whether_it_had_answered() {
    for (heard, kills) in [(None, 0), (Some(Socket::Answers), 1)] {
        let (computer, sidecar) = with_our_core().await;
        starts_anew(&computer, &sidecar);
        if let Some(socket) = heard {
            computer.now(socket);
            sidecar.socket.health().await;
        }
        computer.now(Socket::Silent);
        sidecar.quit().await;
        assert_eq!(computer.ours().kills(), kills);
    }
}

#[tokio::test(start_paused = true)]
async fn a_newer_wish_does_not_begin_the_minute_anew() {
    let (computer, sidecar) = with_our_core().await;
    let first = computer.ours();
    computer.now(Socket::Silent);
    let asked = Instant::now();
    sidecar.reap().await;
    for _ in 0..2 {
        let mut dropped = pin!(sidecar.ensure_running());
        still_waits(&mut dropped).await;
        advance(20 * SECOND).await;
        still_waits(&mut dropped).await;
    }
    assert_eq!(first.kills(), 0);

    sidecar.ensure_running().await.unwrap();

    let waited = asked.elapsed();
    assert!(waited < 70 * SECOND, "{waited:?}");
    assert_eq!((computer.counted()[0], first.kills()), (2, 1));
}

#[tokio::test(start_paused = true)]
async fn a_core_that_begins_to_close_late_has_a_minute_for_it() {
    let (computer, sidecar) = with_our_core().await;
    computer.now(Socket::Silent);
    sidecar.reap().await;
    pass(50).await;
    computer.now(Socket::Refuses);
    pass(55).await;
    assert_eq!(computer.ours().kills(), 0);
    pass(10).await;
    assert_eq!(computer.ours().kills(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_request_that_met_a_busy_socket_was_not_left_and_is_sent_again() {
    let (computer, sidecar) = with_our_core().await;
    starts_anew(&computer, &sidecar);
    computer.now(Socket::Silent);
    sidecar.socket.health().await;
    computer.now(Socket::Busy);
    let mut quitting = pin!(sidecar.quit());
    still_waits(&mut quitting).await;
    advance(3 * SECOND).await;
    still_waits(&mut quitting).await;
    let [_, in_vain] = computer.counted();

    computer.now(Socket::Answers);

    quitting.await;
    assert_eq!(
        (computer.counted(), computer.ours().kills()),
        ([1, in_vain + 1], 0)
    );
}

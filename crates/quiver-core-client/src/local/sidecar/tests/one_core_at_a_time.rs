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
    sidecar.ensure_running(&*computer).await.unwrap();
    (computer, sidecar)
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
    sidecar.reap(computer.clone()).await;
    computer.now(Socket::Refuses);
    let mut starting = pin!(sidecar.ensure_running(&*computer));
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
    sidecar.reap(computer.clone()).await;
    computer.now(Socket::Silent);
    {
        let mut dropped = pin!(sidecar.ensure_running(&*computer));
        still_waits(&mut dropped).await;
        advance(40 * SECOND).await;
        still_waits(&mut dropped).await;
    }
    let mut starting = pin!(sidecar.ensure_running(&*computer));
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
    sidecar.reap(computer.clone()).await;
    let mut starting = pin!(sidecar.ensure_running(&*computer));
    still_waits(&mut starting).await;
    advance(30 * SECOND).await;
    still_waits(&mut starting).await;

    computer.ours_ends();

    starting.await.unwrap();
    sidecar.reap(computer.clone()).await;
    assert_eq!((computer.counted(), ours.kills()), ([1, 1], 0));
}

#[tokio::test(start_paused = true)]
async fn after_a_crash_of_ours_nobody_else_is_asked_to_stop() {
    for comes_back_first in [true, false] {
        let (computer, sidecar) = with_our_core().await;
        computer.ours_ends();
        if comes_back_first {
            sidecar.ensure_running(&*computer).await.unwrap();
        }
        sidecar.reap(computer.clone()).await;
        assert_eq!(computer.counted(), [1, 0], "{comes_back_first}");
    }
}

#[tokio::test(start_paused = true)]
async fn our_core_is_asked_to_stop_once() {
    let (computer, sidecar) = with_our_core().await;
    for _ in 0..2 {
        sidecar.reap(computer.clone()).await;
    }
    assert_eq!((computer.counted(), computer.ours().kills()), ([1, 1], 0));
}

#[tokio::test(start_paused = true)]
async fn our_core_is_not_replaced_because_it_is_slow_once() {
    let (computer, sidecar) = with_our_core().await;
    computer.now(Socket::Silent);
    let mut starting = pin!(sidecar.ensure_running(&*computer));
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
    sidecar.ensure_running(&*computer).await.unwrap();
    assert_eq!((computer.counted(), first.kills()), ([2, 0], 1));
}

#[tokio::test(start_paused = true)]
async fn a_core_that_refuses_is_closing_and_is_neither_asked_nor_killed_nor_doubled() {
    let (computer, sidecar) = with_our_core().await;
    let first = computer.ours();
    computer.now(Socket::Refuses);
    let mut starting = pin!(sidecar.ensure_running(&*computer));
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
    sidecar.reap(computer.clone()).await;
    assert_eq!((computer.counted(), first.kills()), ([1, 1], 0));
    computer.now(Socket::Answers);
    let mut starting = pin!(sidecar.ensure_running(&*computer));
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
    sidecar.reap(computer.clone()).await;
    let wanted_back = Instant::now();
    sidecar.ensure_running(&*computer).await.unwrap();
    let waited = wanted_back.elapsed();
    assert!(waited >= 60 * SECOND, "{waited:?}");
    assert_eq!((computer.counted()[0], first.kills()), (2, 1));
}

#[tokio::test(start_paused = true)]
async fn a_core_nobody_wants_any_more_is_asked_as_soon_as_it_opens_its_socket() {
    let (computer, sidecar) = with_our_core().await;
    sidecar.own.put(Box::new(computer.ours()));
    computer.now(Socket::Refuses);
    sidecar.reap(computer.clone()).await;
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
    sidecar.reap(computer.clone()).await;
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
        sidecar.quit(&*computer).await;
        assert_eq!(begun.elapsed().as_secs(), seconds);
        assert_eq!(computer.ours().kills(), kills);
    }
}

#[tokio::test(start_paused = true)]
async fn quitting_leaves_a_core_that_never_opened_its_socket() {
    let (computer, sidecar) = with_our_core().await;
    let begun = Instant::now();
    sidecar.own.put(Box::new(computer.ours()));
    computer.now(Socket::Refuses);
    sidecar.quit(&*computer).await;
    assert_eq!(
        (begun.elapsed().as_secs(), computer.ours().kills()),
        (10, 0)
    );
}

#[tokio::test(start_paused = true)]
async fn a_core_that_has_not_answered_yet_is_asked_until_it_can_take_it() {
    let (computer, sidecar) = with_our_core().await;
    sidecar.own.put(Box::new(computer.ours()));
    computer.now(Socket::Refuses);
    let mut quitting = pin!(sidecar.quit(&*computer));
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
    sidecar.reap(computer.clone()).await;
    computer.now(Socket::Silent);
    for _ in 0..2 {
        sidecar.quit(&*computer).await;
    }
    assert_eq!(begun.elapsed(), Duration::ZERO);
    assert_eq!((computer.counted(), computer.ours().kills()), ([1, 1], 0));
}

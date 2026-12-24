use std::future::{ready, Future};
use std::pin::{pin, Pin};
use std::sync::Arc;

use tokio::time::advance;

use super::computer::Computer;
use super::socket::Socket;
use super::*;

async fn with_our_core() -> (Arc<Computer>, SidecarManager) {
    let computer = Arc::new(Computer::without_a_core());
    let sidecar = SidecarManager::starting(computer.clone());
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

const SECOND: Duration = Duration::from_secs(1);

#[tokio::test(start_paused = true)]
async fn no_core_is_started_before_ours_has_ended_however_long_it_is_silent() {
    let (computer, sidecar) = with_our_core().await;
    let first = computer.ours();
    sidecar.reap(&*computer).await;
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
    sidecar.reap(&*computer).await;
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
    sidecar.reap(&*computer).await;
    let mut starting = pin!(sidecar.ensure_running(&*computer));
    still_waits(&mut starting).await;
    advance(30 * SECOND).await;
    still_waits(&mut starting).await;

    computer.ours_ends();

    starting.await.unwrap();
    sidecar.reap(&*computer).await;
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
        sidecar.reap(&*computer).await;
        assert_eq!(computer.counted(), [1, 0], "{comes_back_first}");
    }
}

#[tokio::test(start_paused = true)]
async fn our_core_is_asked_to_stop_once() {
    let (computer, sidecar) = with_our_core().await;
    for _ in 0..2 {
        sidecar.reap(&*computer).await;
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
async fn our_core_is_replaced_when_it_never_answers() {
    for socket in [Socket::Refuses, Socket::Silent] {
        let (computer, sidecar) = with_our_core().await;
        let first = computer.ours();
        computer.now(socket);
        sidecar.ensure_running(&*computer).await.unwrap();
        assert_eq!((computer.counted(), first.kills()), ([2, 0], 1));
    }
}

#[tokio::test(start_paused = true)]
async fn our_core_is_killed_when_it_cannot_be_asked_to_stop() {
    let (computer, sidecar) = with_our_core().await;
    computer.now(Socket::Silent);
    sidecar.reap(&*computer).await;
    assert_eq!((computer.counted(), computer.ours().kills()), ([1, 1], 1));
}

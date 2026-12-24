use std::future::Future;
use std::pin::{pin, Pin};

use tokio::time::Instant;

use super::*;
use crate::local::sidecar::testing::{Computer, Socket};

const A_LONG_MIGRATION: Duration = Duration::from_secs(3600);
const CORE_WAITS_FOR_ITS_FOLDER: Duration = Duration::from_secs(54);

fn that_names_us(computer: Computer) -> (Arc<Computer>, SidecarManager) {
    computer.names(&computer.starter);
    let computer = Arc::new(computer);
    let sidecar = computer.sidecar();
    (computer, sidecar)
}

async fn while_it_starts(sidecar: &SidecarManager) {
    let starting = pin!(sidecar.ensure_running());
    let ended = tokio::time::timeout(A_LONG_MIGRATION, starting).await;
    assert!(ended.is_err(), "{ended:?}");
}

#[tokio::test(start_paused = true)]
async fn a_core_is_waited_for_as_long_as_it_says_that_it_starts() {
    for says in [Socket::Starts, Socket::WaitsForFolder] {
        let (computer, sidecar) = that_names_us(Computer::whose_core_starts_as(says));
        while_it_starts(&sidecar).await;
        computer.now(Socket::Answers);
        sidecar.ensure_running().await.unwrap();
        assert_eq!((computer.counted(), computer.ours().kills()), ([1, 0], 0));
    }
}

#[tokio::test(start_paused = true)]
async fn a_core_that_starts_is_asked_to_stop_once_and_never_killed() {
    let (computer, sidecar) = that_names_us(Computer::whose_core_starts_as(Socket::Starts));
    while_it_starts(&sidecar).await;
    let begun = Instant::now();
    sidecar.quit().await;
    assert_eq!(begun.elapsed(), Duration::ZERO);
    while_it_starts(&sidecar).await;
    assert_eq!((computer.counted(), computer.ours().kills()), ([1, 1], 0));

    computer.now(Socket::Refuses);
    while_it_closes(&sidecar).await;
    computer.ours_ends();
    computer.next_starts_as(Socket::Answers);
    sidecar.ensure_running().await.unwrap();
    assert_eq!((computer.counted()[0], computer.ours().kills()), (2, 0));
}

async fn while_it_closes(sidecar: &SidecarManager) {
    let less_than_a_minute = Duration::from_secs(50);
    let ended = tokio::time::timeout(less_than_a_minute, sidecar.ensure_running()).await;
    assert!(ended.is_err(), "{ended:?}");
}

async fn until_one_has_begun<T: std::fmt::Debug>(
    computer: &Computer,
    starting: &mut Pin<&mut impl Future<Output = T>>,
) {
    tokio::select! {
        biased;
        ended = starting => panic!("{ended:?}"),
        () = computer.has_begun() => {}
    }
}

#[tokio::test(start_paused = true)]
async fn a_core_that_was_refused_the_folder_is_started_again() {
    let (computer, sidecar) = that_names_us(Computer::whose_core_starts_as(Socket::WaitsForFolder));
    let mut starting = pin!(sidecar.ensure_running());
    for started in 1..=3 {
        until_one_has_begun(&computer, &mut starting).await;
        let waited = tokio::time::timeout(CORE_WAITS_FOR_ITS_FOLDER, &mut starting).await;
        assert!(waited.is_err(), "{waited:?}");
        assert_eq!(computer.counted(), [started, 0]);
        computer.now(Socket::Refuses);
        computer.ours_ends();
    }
    computer.next_starts_as(Socket::Answers);
    starting.await.unwrap();
    assert_eq!(computer.counted(), [4, 0]);
}

#[tokio::test(start_paused = true)]
async fn a_core_that_fails_while_it_starts_is_a_failure() {
    let (computer, sidecar) = that_names_us(Computer::whose_core_starts_as(Socket::Starts));
    let mut starting = pin!(sidecar.ensure_running());
    until_one_has_begun(&computer, &mut starting).await;
    let waited = tokio::time::timeout(A_LONG_MIGRATION, &mut starting).await;
    assert!(waited.is_err(), "{waited:?}");
    computer.now(Socket::Refuses);
    computer.ours_ends();
    assert!(starting.await.is_err());
    assert_eq!(computer.counted(), [1, 0]);
}

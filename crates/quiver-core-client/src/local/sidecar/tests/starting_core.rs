use std::pin::pin;

use tokio::time::Instant;

use super::waiting::{goes_on_until, still_waits_after};
use super::*;
use crate::local::sidecar::testing::{Computer, Socket};

const LOOKS_OF_AN_HOUR: usize = 5 * 3600;
const LOOKS_WHILE_THE_FOLDER_IS_HELD: usize = 5 * 54;
const LOOKS_OF_LESS_THAN_A_MINUTE: usize = 5 * 50;

fn that_names_us(computer: Computer) -> (Arc<Computer>, SidecarManager) {
    computer.names(&computer.starter);
    let computer = Arc::new(computer);
    let sidecar = computer.sidecar();
    (computer, sidecar)
}

#[tokio::test(start_paused = true)]
async fn a_core_is_waited_for_as_long_as_it_says_that_it_starts() {
    for says in [Socket::Starts, Socket::WaitsForFolder] {
        let (computer, sidecar) = that_names_us(Computer::whose_core_starts_as(says));
        still_waits_after(LOOKS_OF_AN_HOUR, &computer, &sidecar).await;
        computer.now(Socket::Answers);
        sidecar.ensure_running().await.unwrap();
        assert_eq!((computer.counted(), computer.ours().kills()), ([1, 0], 0));
    }
}

#[tokio::test(start_paused = true)]
async fn a_core_that_starts_is_asked_to_stop_once_and_never_killed() {
    let (computer, sidecar) = that_names_us(Computer::whose_core_starts_as(Socket::Starts));
    still_waits_after(LOOKS_OF_AN_HOUR, &computer, &sidecar).await;
    let begun = Instant::now();
    sidecar.quit().await;
    assert_eq!(begun.elapsed(), Duration::ZERO);
    still_waits_after(LOOKS_OF_AN_HOUR, &computer, &sidecar).await;
    assert_eq!((computer.counted(), computer.ours().kills()), ([1, 1], 0));

    computer.now(Socket::Refuses);
    still_waits_after(LOOKS_OF_LESS_THAN_A_MINUTE, &computer, &sidecar).await;
    computer.ours_ends();
    computer.next_starts_as(Socket::Answers);
    sidecar.ensure_running().await.unwrap();
    assert_eq!((computer.counted()[0], computer.ours().kills()), (2, 0));
}

#[tokio::test(start_paused = true)]
async fn a_core_that_was_refused_the_folder_is_started_again() {
    let (computer, sidecar) = that_names_us(Computer::whose_core_starts_as(Socket::WaitsForFolder));
    let mut starting = pin!(sidecar.ensure_running());
    for started in 1..=3 {
        goes_on_until(computer.has_begun(), &mut starting).await;
        let looked = computer.is_looked_at(LOOKS_WHILE_THE_FOLDER_IS_HELD);
        goes_on_until(looked, &mut starting).await;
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
    goes_on_until(computer.has_begun(), &mut starting).await;
    let looked = computer.is_looked_at(LOOKS_OF_AN_HOUR);
    goes_on_until(looked, &mut starting).await;
    computer.now(Socket::Refuses);
    computer.ours_ends();
    assert!(starting.await.is_err());
    assert_eq!(computer.counted(), [1, 0]);
}

use super::waiting::still_waits_after;
use super::*;
use crate::local::sidecar::testing::{Computer, Socket};

const LOOKS_OF_SOME_SECONDS: usize = 25;
const STRANGER: &str = "a-run-before-this-one";

async fn with_a_core_that_names_us() -> (Arc<Computer>, SidecarManager) {
    let computer = Arc::new(Computer::without_a_core());
    computer.names(&computer.starter);
    let sidecar = computer.sidecar();
    sidecar.ensure_running().await.unwrap();
    (computer, sidecar)
}

async fn asked_to_stop(
    computer: &Arc<Computer>,
    sidecar: &SidecarManager,
) -> usize {
    sidecar.quit().await;
    let [_, asked] = computer.counted();
    asked
}

#[tokio::test(start_paused = true)]
async fn a_core_that_replaced_ours_is_still_ours() {
    let (computer, sidecar) = with_a_core_that_names_us().await;
    computer.ours_ends();
    sidecar.ensure_running().await.unwrap();
    assert_eq!(computer.counted(), [1, 0]);
    assert_eq!(asked_to_stop(&computer, &sidecar).await, 1);
}

#[tokio::test(start_paused = true)]
async fn a_core_started_after_ours_was_stopped_is_never_asked_to_stop() {
    for has_ours_ended in [true, false] {
        let (computer, sidecar) = with_a_core_that_names_us().await;
        if has_ours_ended {
            computer.ours_ends();
        }
        computer.names_nobody();
        let asked = asked_to_stop(&computer, &sidecar).await;
        let kills = computer.ours().kills();
        assert_eq!((asked, kills), (0, 0), "{has_ours_ended}");
    }
}

#[tokio::test(start_paused = true)]
async fn a_core_left_by_an_earlier_run_is_adopted_and_stays() {
    let computer = Arc::new(Computer::without_a_core());
    computer.names(STRANGER);
    computer.now(Socket::Answers);
    let sidecar = computer.sidecar();
    sidecar.ensure_running().await.unwrap();
    sidecar.reap().await;
    sidecar.quit().await;
    assert_eq!(computer.counted(), [0, 0]);
}

#[tokio::test(start_paused = true)]
async fn a_core_left_for_an_update_is_taken_over_and_asked_to_stop_once() {
    let before = StarterId::new();
    let computer = Arc::new(Computer::that_takes_over(&before));
    computer.names(&before);
    computer.now(Socket::Answers);
    let sidecar = computer.sidecar();
    sidecar.ensure_running().await.unwrap();
    assert_eq!(computer.counted(), [0, 0]);
    assert_eq!(asked_to_stop(&computer, &sidecar).await, 1);
    assert_eq!(asked_to_stop(&computer, &sidecar).await, 1);
}

#[tokio::test(start_paused = true)]
async fn a_strangers_core_is_not_asked_by_a_run_that_took_an_id_over() {
    let computer = Arc::new(Computer::that_takes_over(&StarterId::new()));
    computer.names(STRANGER);
    computer.now(Socket::Answers);
    let sidecar = computer.sidecar();
    sidecar.ensure_running().await.unwrap();
    sidecar.reap().await;
    assert_eq!(asked_to_stop(&computer, &sidecar).await, 0);
    assert_eq!(computer.counted(), [0, 0]);
}

#[tokio::test(start_paused = true)]
async fn an_id_with_no_core_behind_it_starts_one_like_any_other() {
    let before = StarterId::new();
    let computer = Arc::new(Computer::that_takes_over(&before));
    computer.names(&before);
    let sidecar = computer.sidecar();
    sidecar.ensure_running().await.unwrap();
    assert_eq!(computer.counted(), [1, 0]);
    assert_eq!(asked_to_stop(&computer, &sidecar).await, 1);
}

#[tokio::test(start_paused = true)]
async fn an_older_core_that_names_nobody_is_ours_by_its_handle() {
    let computer = Arc::new(Computer::without_a_core());
    let sidecar = computer.sidecar();
    sidecar.ensure_running().await.unwrap();
    assert_eq!(asked_to_stop(&computer, &sidecar).await, 1);
}

#[tokio::test(start_paused = true)]
async fn no_core_is_started_before_the_one_that_replaced_ours_has_closed() {
    let (computer, sidecar) = with_a_core_that_names_us().await;
    computer.ours_ends();
    sidecar.reap().await;
    assert_eq!(computer.counted(), [1, 1]);
    still_waits_after(LOOKS_OF_SOME_SECONDS, &computer, &sidecar).await;

    computer.now(Socket::Refuses);

    sidecar.ensure_running().await.unwrap();
    assert_eq!(computer.counted(), [2, 1]);
}

#[tokio::test(start_paused = true)]
async fn a_successor_is_asked_to_stop_only_while_it_says_that_it_is_ours() {
    let (computer, sidecar) = with_a_core_that_names_us().await;
    computer.ours_ends();
    sidecar.let_ours_go().await;
    computer.now(Socket::Silent);
    assert_eq!(asked_to_stop(&computer, &sidecar).await, 0);
}

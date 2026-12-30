mod asked_core;
mod slow_transport;

use std::pin::pin;
use std::sync::atomic::Ordering;

use self::asked_core::AskedCore;
use super::*;
use crate::local::sidecar::hearing::Phase;

const LONG: Duration = Duration::from_secs(60);

fn question() -> Request<Vec<u8>> {
    Request::new(Vec::new())
}

#[tokio::test]
async fn every_kind_of_question_tells_how_the_core_is() {
    let core = AskedCore::with_a_new_core();
    assert!(core.socket.open_ws("/v0/arrow").await.is_err());
    assert_eq!(core.slot.phase(), Phase::Serving);
    assert!(core.socket.request_stream(question(), LONG).await.is_err());
    assert_eq!(core.slot.phase(), Phase::Closing);

    core.starts_a_core();
    core.transport.answers.notify_one();
    core.socket.request(question()).await.unwrap();
    assert_eq!(core.slot.phase(), Phase::Serving);
}

#[tokio::test(start_paused = true)]
async fn a_question_that_waited_in_vain_tells_that_the_socket_is_open() {
    let core = AskedCore::with_a_new_core();
    assert_eq!(core.socket.health().await, Heard::from(Reply::Silent));
    assert_eq!(core.slot.phase(), Phase::Migrating);
}

#[tokio::test(start_paused = true)]
async fn a_question_that_was_dropped_tells_nothing() {
    let core = AskedCore::with_a_new_core();
    let dropped = tokio::time::timeout(LONG, core.socket.request(question())).await;
    assert!(dropped.is_err());
    assert_eq!(core.slot.phase(), Phase::Starting);
}

#[tokio::test]
async fn an_answer_is_heard_only_into_the_core_that_was_asked() {
    let core = AskedCore::with_a_new_core();
    let mut asked = pin!(core.socket.request(question()));
    tokio::select! {
        biased;
        answer = &mut asked => panic!("{answer:?}"),
        () = std::future::ready(()) => {}
    }
    core.starts_a_core();
    core.transport.answers.notify_one();
    asked.await.unwrap();
    assert_eq!(core.slot.phase(), Phase::Starting);
}

#[tokio::test]
async fn an_answer_that_nothing_can_be_served_yet_does_not_count_as_serving() {
    let core = AskedCore::with_a_new_core();
    core.transport.answers.notify_one();
    core.transport.is_starting.store(true, Ordering::SeqCst);
    core.socket.request(question()).await.unwrap();
    assert_eq!(core.slot.phase(), Phase::Starting);
}

mod here;
mod late;

use std::pin::pin;

use self::here::Here;
use super::*;
use crate::local::sidecar::phase::Phase;

const LONG: Duration = Duration::from_secs(60);

fn question() -> Request<Vec<u8>> {
    Request::new(Vec::new())
}

#[tokio::test]
async fn every_kind_of_question_tells_how_the_core_is() {
    let here = Here::with_a_new_core();
    assert!(here.socket.open_ws("/v0/arrow").await.is_err());
    assert_eq!(here.slot.phase(), Phase::Serving);
    assert!(here.socket.request_stream(question(), LONG).await.is_err());
    assert_eq!(here.slot.phase(), Phase::Closing);

    here.starts_a_core();
    here.late.answers.notify_one();
    here.socket.request(question()).await.unwrap();
    assert_eq!(here.slot.phase(), Phase::Serving);
}

#[tokio::test(start_paused = true)]
async fn a_question_that_waited_in_vain_tells_that_the_socket_is_open() {
    let here = Here::with_a_new_core();
    assert_eq!(here.socket.ask("GET", "/", LONG).await, Reply::Silent);
    assert_eq!(here.slot.phase(), Phase::Migrating);
}

#[tokio::test(start_paused = true)]
async fn a_question_that_was_dropped_tells_nothing() {
    let here = Here::with_a_new_core();
    let dropped = tokio::time::timeout(LONG, here.socket.request(question())).await;
    assert!(dropped.is_err());
    assert_eq!(here.slot.phase(), Phase::Starting);
}

#[tokio::test]
async fn an_answer_is_heard_only_into_the_core_that_was_asked() {
    let here = Here::with_a_new_core();
    let mut asked = pin!(here.socket.request(question()));
    tokio::select! {
        biased;
        answer = &mut asked => panic!("{answer:?}"),
        () = std::future::ready(()) => {}
    }
    here.starts_a_core();
    here.late.answers.notify_one();
    asked.await.unwrap();
    assert_eq!(here.slot.phase(), Phase::Starting);
}

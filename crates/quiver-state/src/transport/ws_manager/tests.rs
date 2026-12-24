use std::time::Duration;

use tokio::sync::mpsc;

use super::*;
use crate::core_api::FakeCoreApi;

fn collector() -> (
    impl Fn(&Value) + Send + Sync + 'static,
    mpsc::UnboundedReceiver<Value>,
) {
    let (tx, rx) = mpsc::unbounded_channel();
    (move |v: &Value| drop(tx.send(v.clone())), rx)
}

#[tokio::test(start_paused = true)]
async fn delivers_parsed_frames_to_every_subscriber_over_one_socket() {
    let api = FakeCoreApi::new();
    let ws = WsManager::new(Arc::new(api.clone()));
    let (cb1, mut rx1) = collector();
    let (cb2, mut rx2) = collector();
    let _s1 = ws.subscribe("/v0/arrow", cb1);
    let _s2 = ws.subscribe("/v0/arrow", cb2);
    api.wait_stream("/v0/arrow", 0)
        .await
        .send_text(r#"{"a":1}"#);
    assert_eq!(rx1.recv().await.unwrap(), json!({"a":1}));
    assert_eq!(rx2.recv().await.unwrap(), json!({"a":1}));
    assert_eq!(api.open_count("/v0/arrow"), 1);
}

#[tokio::test(start_paused = true)]
async fn passes_an_unparseable_frame_through_raw() {
    let api = FakeCoreApi::new();
    let ws = WsManager::new(Arc::new(api.clone()));
    let (cb, mut rx) = collector();
    let _s = ws.subscribe("/e", cb);
    api.wait_stream("/e", 0).await.send_text("not json");
    assert_eq!(rx.recv().await.unwrap(), json!("not json"));
}

#[tokio::test(start_paused = true)]
async fn keeps_the_channel_open_while_subscribers_remain_and_closes_with_the_last() {
    let api = FakeCoreApi::new();
    let ws = WsManager::new(Arc::new(api.clone()));
    let (cb1, _rx1) = collector();
    let (cb2, mut rx2) = collector();
    let s1 = ws.subscribe("/e", cb1);
    let s2 = ws.subscribe("/e", cb2);
    let handle = api.wait_stream("/e", 0).await;
    s1.unsubscribe();
    handle.send_text("1");
    assert_eq!(rx2.recv().await.unwrap(), json!(1));
    s2.unsubscribe();
    handle.dropped().await;
}

#[tokio::test(start_paused = true)]
async fn announces_a_reconnect_with_the_sentinel() {
    let api = FakeCoreApi::new();
    let ws = WsManager::new(Arc::new(api.clone()));
    let (cb, mut rx) = collector();
    let _s = ws.subscribe("/e", cb);
    api.wait_stream("/e", 0).await.close(None);
    let sentinel = rx.recv().await.unwrap();
    assert!(is_reconnect_sentinel(&sentinel));
    assert_eq!(api.open_count("/e"), 2);
    assert!(!is_reconnect_sentinel(&json!({"reconnected": 1})));
    assert!(!is_reconnect_sentinel(&json!("x")));
}

#[tokio::test(start_paused = true)]
async fn backs_off_exponentially_across_failures_and_resets_after_a_successful_open() {
    let api = FakeCoreApi::new();
    api.fail_opens("/e", 3);
    let ws = WsManager::new(Arc::new(api.clone()));
    let (cb, mut rx) = collector();
    let start = tokio::time::Instant::now();
    let _s = ws.subscribe("/e", cb);
    assert!(is_reconnect_sentinel(&rx.recv().await.unwrap()));
    assert!(is_reconnect_sentinel(&rx.recv().await.unwrap()));
    assert_eq!(start.elapsed(), Duration::from_secs(3));
    assert!(is_reconnect_sentinel(&rx.recv().await.unwrap()));
    assert_eq!(start.elapsed(), Duration::from_secs(7));
    let handle = api.wait_stream("/e", 3).await;
    let before = tokio::time::Instant::now();
    handle.close(None);
    assert!(is_reconnect_sentinel(&rx.recv().await.unwrap()));
    assert_eq!(before.elapsed(), Duration::from_secs(1));
}

#[tokio::test(start_paused = true)]
async fn does_not_resurrect_a_socket_nobody_listens_to() {
    let api = FakeCoreApi::new();
    let ws = WsManager::new(Arc::new(api.clone()));
    let (cb, _rx) = collector();
    let s = ws.subscribe("/e", cb);
    let handle = api.wait_stream("/e", 0).await;
    handle.close(None);
    handle.dropped().await;
    s.unsubscribe();
    tokio::time::advance(Duration::from_secs(60)).await;
    let _s = ws.subscribe("/e", |_| {});
    api.wait_stream("/e", 1).await;
    assert_eq!(api.open_count("/e"), 2);
}

#[tokio::test]
async fn whoever_comes_after_the_last_has_left_gets_a_stream_of_its_own() {
    let api = FakeCoreApi::new();
    let ws = WsManager::new(Arc::new(api.clone()));
    ws.subscribe("/e", |_| {}).unsubscribe();
    let (cb, mut rx) = collector();
    let _s = ws.subscribe("/e", cb);
    api.wait_stream("/e", 0).await.send_text("1");
    assert_eq!(rx.recv().await.unwrap(), json!(1));
}

#[tokio::test]
async fn a_stream_that_was_left_tells_nothing_to_the_one_after_it() {
    let ws = WsManager::new(Arc::new(FakeCoreApi::new()));
    let left = ws.subscribe("/e", |_| {});
    let channel = left.listener;
    left.unsubscribe();
    let (cb, mut rx) = collector();
    let after = ws.subscribe("/e", cb);
    ws.channels.tell("/e", channel, &json!("late"));
    ws.channels.tell("/e", after.listener, &json!("own"));
    assert_eq!(rx.recv().await.unwrap(), json!("own"));
}

#[tokio::test]
async fn a_listener_that_leaves_may_take_another_one_with_it() {
    let api = FakeCoreApi::new();
    let ws = WsManager::new(Arc::new(api.clone()));
    let held = ws.subscribe("/held", |_| {});
    let holder = ws.subscribe("/holder", move |_| {
        let _ = &held;
    });
    let streams = [
        api.wait_stream("/held", 0).await,
        api.wait_stream("/holder", 0).await,
    ];
    holder.unsubscribe();
    for stream in streams {
        stream.dropped().await;
    }
}

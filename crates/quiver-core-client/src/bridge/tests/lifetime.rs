use super::*;

#[tokio::test]
async fn daemon_initiated_close_retires_the_connection() {
    let _serialised = crate::SOCKET_TESTS.lock().await;

    let (listener, transport) = listening().await;
    let manager = WsBridgeManager::new();

    let (tx, rx) = oneshot::channel();
    let opened = open_bridge(
        &transport,
        "c1".to_string(),
        "/v0/x".to_string(),
        sentinel_sink(tx),
        &manager,
    );
    let (opened, _) = tokio::join!(opened, accept_then_close(&listener));
    opened.unwrap();

    rx.await.expect("the shim must be told the daemon closed");

    assert!(
        manager.connections.lock().unwrap().is_empty(),
        "the daemon closed the stream, so the connection must be retired; a connection \
			 left in the map strands its writer task on the socket's write half and burns \
			 one of the app's descriptors for good"
    );
}

#[tokio::test]
async fn explicit_close_releases_the_socket_against_a_daemon_that_never_reacts() {
    let _serialised = crate::SOCKET_TESTS.lock().await;

    let (listener, transport) = listening().await;
    spawn_wedged_daemon(listener);
    let manager = WsBridgeManager::new();

    let reader = open_bridge(
        &transport,
        "c1".to_string(),
        "/v0/x".to_string(),
        silent_sink(),
        &manager,
    )
    .await
    .unwrap();

    manager.close("c1");

    reader
        .await
        .expect("retiring a connection must end its reader, whatever the daemon does");
}

#[tokio::test]
async fn close_all_retires_connections_a_reloaded_page_abandoned() {
    let _serialised = crate::SOCKET_TESTS.lock().await;

    let (listener, transport) = listening().await;
    spawn_wedged_daemon(listener);
    let manager = WsBridgeManager::new();

    let seen = Arc::new(Mutex::new(Vec::new()));
    let reader = open_bridge(
        &transport,
        "c1".to_string(),
        "/v0/x".to_string(),
        recording_sink(&seen),
        &manager,
    )
    .await
    .unwrap();

    manager.close_all();

    reader.await.expect("a page load must end its readers");

    assert!(manager.connections.lock().unwrap().is_empty());

    let announced = seen.lock().unwrap().clone();
    assert!(
        announced.is_empty(),
        "a page load must not announce a close: the sentinel is what makes the \
			 shim reconnect, and the ids it would reconnect belong to a page that no \
			 longer exists. Got {announced:?}"
    );
}

// ── Beyond Crowbar's four lifetime tests ──────────────────────────────
// The four above are the descriptor-lifetime regression suite and say
// nothing about what the bridge carries, because Crowbar's peers close or
// wedge before a single frame moves. The rest of this module covers what
// the ported code actually does with a live stream — and each of these
// paths is reached in the app only through `lib.rs`'s command wrappers,
// which are coverage-excluded, so it has to be asserted from here.

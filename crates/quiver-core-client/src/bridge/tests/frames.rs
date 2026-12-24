use super::*;

#[tokio::test]
async fn text_frames_reach_the_sink_verbatim_and_other_frames_are_skipped() {
    let _serialised = crate::SOCKET_TESTS.lock().await;

    const FRAME: &str = r#"{"id":"a","name":"arrow"}"#;

    let (listener, transport) = listening().await;
    let manager = WsBridgeManager::new();

    let seen = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&seen);
    let (closed_tx, closed_rx) = oneshot::channel();
    let closed_tx = Mutex::new(Some(closed_tx));
    let sink = ClosureSink(move |frame: String| {
        recorded.lock().unwrap().push(frame.clone());
        if frame == WS_CLOSE_SENTINEL {
            if let Some(tx) = closed_tx.lock().unwrap().take() {
                let _ = tx.send(());
            }
        }
    });

    let peer = async {
        let (stream, _) = listener.accept().await.expect("accept");
        let mut ws = tokio_tungstenite::accept_async(stream)
            .await
            .expect("upgrade");
        ws.send(Message::Binary(vec![0xde, 0xad]))
            .await
            .expect("send binary");
        ws.send(Message::Text(FRAME.to_string()))
            .await
            .expect("send text");
        ws.close(None).await.expect("close");
    };

    let opened = open_bridge(
        &transport,
        "c1".to_string(),
        "/v0/x".to_string(),
        sink,
        &manager,
    );
    let (opened, _) = tokio::join!(opened, peer);
    opened.unwrap();

    closed_rx
        .await
        .expect("the daemon closed, so the sentinel must arrive");

    assert_eq!(
        *seen.lock().unwrap(),
        vec![FRAME.to_string(), WS_CLOSE_SENTINEL.to_string()],
        "the sink must see the text frame byte-for-byte and nothing else before \
			 the sentinel: a skipped frame that reached it would be parsed as a DTO, \
			 and one that ended the stream would trigger a needless reconnect"
    );
}

#[tokio::test]
async fn a_frame_sent_by_the_webview_reaches_the_daemon_verbatim() {
    let _serialised = crate::SOCKET_TESTS.lock().await;

    const FRAME: &str = r#"{"op":"subscribe","id":"a"}"#;

    let (listener, transport) = listening().await;
    let manager = WsBridgeManager::new();

    let peer = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.expect("accept");
        let mut ws = tokio_tungstenite::accept_async(stream)
            .await
            .expect("upgrade");
        ws.next().await.expect("a frame").expect("a readable frame")
    });

    let reader = open_bridge(
        &transport,
        "c1".to_string(),
        "/v0/x".to_string(),
        silent_sink(),
        &manager,
    )
    .await
    .unwrap();

    manager
        .send("c1", FRAME.to_string())
        .expect("a live connection must accept frames");

    assert_eq!(
        peer.await.unwrap(),
        Message::Text(FRAME.to_string()),
        "the daemon must receive the frame the webview published, unaltered"
    );

    manager.close("c1");
    reader.await.expect("the reader must retire with it");
}

/// The shim sends on ids it believes are open; a stale one must come back as
/// an error it can act on, not a silently dropped frame.
#[test]
fn sending_on_a_connection_that_was_never_opened_is_an_error() {
    let manager = WsBridgeManager::new();

    let err = manager.send("nope", "{}".to_string()).unwrap_err();

    assert_eq!(err.to_string(), "no open ws connection nope");
}

/// The one state in which a live map entry has a dead writer: the writer task
/// ended (its socket died) before the reader retired the entry. Distinct from
/// the case above — the id IS open — and the shim is told so, rather than
/// having the frame vanish into a channel nobody drains.
#[test]
fn sending_over_a_connection_whose_writer_has_ended_is_an_error() {
    let manager = WsBridgeManager::new();
    let (tx, rx) = mpsc::unbounded_channel();
    let (cancel, _cancelled) = oneshot::channel();
    drop(rx); // the writer task is gone, but its entry is not
    manager.connections.lock().unwrap().insert(
        "c1".to_string(),
        Connection {
            generation: 0,
            tx,
            _cancel: cancel,
        },
    );

    let err = manager.send("c1", "{}".to_string()).unwrap_err();

    assert_eq!(err.to_string(), "ws connection c1 is closed");
}

#[tokio::test]
async fn a_dial_that_fails_leaves_no_connection_behind() {
    let _serialised = crate::SOCKET_TESTS.lock().await;

    let transport = HttpTransport::new("http://127.0.0.1:0".to_string(), None);

    let manager = WsBridgeManager::new();
    let err = open_bridge(
        &transport,
        "c1".to_string(),
        "/v0/x?token=secret".to_string(),
        silent_sink(),
        &manager,
    )
    .await
    .unwrap_err();

    let said = err.to_string();
    assert!(
        said.starts_with("open ws /v0/x: connect failed"),
        "the error must name the route without its query, and the cause; got {said}"
    );
    assert!(
        manager.connections.lock().unwrap().is_empty(),
        "a failed open must not register a connection"
    );
}

#[tokio::test]
async fn a_writer_whose_socket_died_stops_draining() {
    let _serialised = crate::SOCKET_TESTS.lock().await;

    let (listener, transport) = listening().await;
    let (kill, killed) = oneshot::channel::<()>();
    tokio::spawn(async move {
        let (stream, _) = listener.accept().await.expect("accept");
        #[allow(deprecated)]
        stream
            .set_linger(Some(Duration::ZERO))
            .expect("linger 0 makes close send an RST");
        let ws = tokio_tungstenite::accept_async(stream)
            .await
            .expect("upgrade");
        let _ = killed.await;
        drop(ws);
    });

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

    kill.send(())
        .expect("the peer must still be holding the socket open");

    let tx = manager
        .sender("c1")
        .expect("a live connection has a sender");

    tokio::time::timeout(Duration::from_secs(5), async {
        while !manager.connections.lock().unwrap().is_empty() {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    })
    .await
    .expect("the reader must retire a connection whose socket was reset");

    tx.send(Message::Text("{}".to_string()))
        .expect("the writer task is still draining its channel");

    tokio::time::timeout(Duration::from_secs(5), reader)
        .await
        .expect("a write that cannot succeed must end the writer, and with it the reader")
        .unwrap();

    drop(tx);
}

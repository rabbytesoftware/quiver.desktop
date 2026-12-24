use super::*;
use crate::bridge::open_bridge;
use crate::manager::testing::{Scripted, Tick};
use http::Request;
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::sync::mpsc;

#[tokio::test]
async fn a_switch_retires_the_outgoing_connections_streams() {
    let _serialised = crate::SOCKET_TESTS.lock().await;

    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(async move {
        if let Ok((stream, _)) = listener.accept().await {
            if let Ok(_ws) = tokio_tungstenite::accept_async(stream).await {
                std::future::pending::<()>().await;
            }
        }
    });
    let transport = HttpTransport::new(format!("http://{addr}"), None);

    let torn_down = Arc::new(AtomicBool::new(false));
    let manager = manager_with(StubConnection::boxed("local", Arc::clone(&torn_down)));
    knows(&manager, "a");
    let announced = Arc::new(Mutex::new(Vec::new()));
    let reader = open_bridge(
        &transport,
        "c1".to_string(),
        "/v0/x".to_string(),
        Recorder(Arc::clone(&announced)),
        manager.bridge(),
    )
    .await
    .expect("the stream must open");

    let next = StubConnection::boxed_of_kind("a", ConnectionKind::Remote);
    manager
        .switch_to("a", async { Ok(next) })
        .await
        .expect("the switch must succeed");

    tokio::time::timeout(Duration::from_secs(5), reader)
        .await
        .expect(
            "a switch must end the outgoing connection's readers: a stream left open \
				 holds a socket to a peer the app has switched away from, for the life of \
				 the process",
        )
        .expect("the reader task must not panic");

    assert!(
        torn_down.load(Ordering::Relaxed),
        "the outgoing connection must still be torn down"
    );
    let announced = announced.lock().unwrap().clone();
    assert!(
        announced.is_empty(),
        "a switch must retire streams silently: the close sentinel is what makes the \
			 shim reconnect, and reconnecting mid-switch dials the peer being left. \
			 Got {announced:?}"
    );
}

#[tokio::test]
async fn a_switch_that_never_finishes_preparing_still_leaves_the_app_readable() {
    let manager = Arc::new(manager_with(StubConnection::boxed(
        "local",
        Arc::new(AtomicBool::new(false)),
    )));

    let switching = tokio::spawn({
        let manager = Arc::clone(&manager);
        async move {
            manager
                .switch_to("a", async {
                    std::future::pending::<()>().await;
                    unreachable!("a stalled peer never answers")
                })
                .await
        }
    });

    tokio::task::yield_now().await;

    tokio::time::timeout(Duration::from_secs(5), manager.transport())
        .await
        .expect(
            "a switch that is still dialling must not hold any lock on the active \
				 connection: every quiver:// request in the app takes that read lock",
        );

    switching.abort();
}

#[tokio::test]
async fn a_switch_whose_preparation_fails_changes_nothing() {
    let _serialised = crate::SOCKET_TESTS.lock().await;

    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(async move {
        if let Ok((stream, _)) = listener.accept().await {
            if let Ok(_ws) = tokio_tungstenite::accept_async(stream).await {
                std::future::pending::<()>().await;
            }
        }
    });

    let torn_down = Arc::new(AtomicBool::new(false));
    let manager = manager_with(StubConnection::boxed("local", Arc::clone(&torn_down)));
    let bridge = Arc::clone(manager.bridge());
    let reader = open_bridge(
        &HttpTransport::new(format!("http://{addr}"), None),
        "c1".to_string(),
        "/v0/x".to_string(),
        Recorder(Arc::new(Mutex::new(Vec::new()))),
        &bridge,
    )
    .await
    .expect("the stream must open");

    let err = manager
        .switch_to("nope", async {
            Err(Error::ConnectionNotFound("nope".into()))
        })
        .await
        .expect_err("a failed preparation must fail the switch");
    assert_eq!(err.to_string(), "connection nope not found");

    assert_eq!(
        active_id(&manager).await,
        "local",
        "a failed switch must leave the previous connection active"
    );
    assert!(
        !torn_down.load(Ordering::Relaxed),
        "a failed switch must not tear down the connection it failed to replace"
    );
    assert!(
        !reader.is_finished(),
        "a failed switch must leave the previous connection's streams open: the \
			 frontend is still talking to that peer"
    );

    bridge.close_all();
    let _ = tokio::time::timeout(Duration::from_secs(5), reader).await;
}

#[tokio::test]
async fn a_switch_tells_who_is_active_before_it_tells_how_it_went() {
    for status in [CoreStatus::Ready, CoreStatus::Disconnected] {
        let h = harness(
            StubConnection::boxed_of_kind("remote-1", ConnectionKind::Remote),
            None,
        );
        let next = StubConnection::boxed_that_starts(status);
        h.manager
            .switch_to("local", async { Ok(next) })
            .await
            .unwrap();
        let wanted = ["Starting".to_owned(), "local".into(), format!("{status:?}")];
        assert_eq!(h.events.told(), wanted);
        assert_eq!(h.manager.active_connection().await.id, "local");
    }
}

#[tokio::test]
async fn a_connection_that_comes_back_says_so_and_only_a_local_one_is_announced_again() {
    for (id, kind, announced_again) in [
        ("local", ConnectionKind::Local, 1),
        ("remote-1", ConnectionKind::Remote, 0),
    ] {
        let core = Arc::new(Scripted::answering(&[false, false, false, true]));
        let mut connection = StubConnection::of_kind(id, kind, Arc::default());
        connection.transport = core.clone();
        let (announce, mut announced) = mpsc::unbounded_channel();
        let h = harness(Box::new(connection), Some(Arc::new(Announcing(announce))));
        if let Some(announcing) = h.manager.start_active().await {
            announcing.await.unwrap();
            announced.recv().await.unwrap();
        }
        let asked = h.manager.transport().await;
        assert!(asked.request(Request::new(Vec::new())).await.is_err());
        core.asked.notified().await;
        core.asked.notified().await;
        h.hand.tick(&[Tick::Usual; 2]);
        let told = h.events.told_all(4).await;
        assert_eq!(told, ["Starting", "Ready", "Disconnected", "Ready"], "{id}");
        drop(h);
        let mut again = 0;
        while announced.recv().await.is_some() {
            again += 1;
        }
        assert_eq!(again, announced_again, "{id}");
    }
}

#[tokio::test]
async fn a_computer_that_woke_asks_at_once_and_a_lost_connection_says_why() {
    let core = Arc::new(Scripted::answering(&[false; 4]));
    let mut connection = StubConnection::new("local", Arc::default());
    connection.transport = core.clone();
    let h = harness(Box::new(connection), None);
    h.manager.start().await;
    h.manager.computer_woke();
    core.asked.notified().await;
    assert!(h.manager.reason_it_is_lost().is_none());
    h.hand.tick(&[Tick::Usual; 3]);
    h.events.told_all(3).await;
    let reason = h.manager.reason_it_is_lost();
    assert!(matches!(reason, Some(Error::Connect(_))), "{reason:?}");
}

#[tokio::test]
async fn a_successful_switch_installs_the_new_connection_and_retires_the_old() {
    let torn_down = Arc::new(AtomicBool::new(false));
    let manager = manager_with(StubConnection::boxed("local", Arc::clone(&torn_down)));

    knows(&manager, "remote-1");
    manager
        .switch_to("remote-1", async {
            Ok(StubConnection::boxed(
                "remote-1",
                Arc::new(AtomicBool::new(false)),
            ))
        })
        .await
        .expect("the switch must succeed");

    assert_eq!(active_id(&manager).await, "remote-1");
    assert!(
        torn_down.load(Ordering::Relaxed),
        "the outgoing connection must be torn down"
    );
}

#[tokio::test]
async fn shutdown_tears_down_the_active_connection() {
    let torn_down = Arc::new(AtomicBool::new(false));
    let manager = manager_with(StubConnection::boxed("local", Arc::clone(&torn_down)));

    manager.shutdown().await;

    assert!(
        torn_down.load(Ordering::Relaxed),
        "quitting must tear the active connection down: nothing else can kill \
			 the daemon this app spawned"
    );
}

#[tokio::test]
async fn shutdown_during_a_stalled_switch_still_reaps() {
    let torn_down = Arc::new(AtomicBool::new(false));
    let manager = Arc::new(manager_with(StubConnection::boxed(
        "local",
        Arc::clone(&torn_down),
    )));

    let switching = tokio::spawn({
        let manager = Arc::clone(&manager);
        async move {
            manager
                .switch_to("a", async {
                    std::future::pending::<()>().await;
                    unreachable!("a stalled peer never answers")
                })
                .await
        }
    });

    tokio::task::yield_now().await;

    tokio::time::timeout(Duration::from_secs(5), manager.shutdown())
        .await
        .expect("a quit must not wait on a switch that is still dialling");
    assert!(
        torn_down.load(Ordering::Relaxed),
        "and it must still reap the connection that is active"
    );

    switching.abort();
}

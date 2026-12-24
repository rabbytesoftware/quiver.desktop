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

    let bridge = WsBridgeManager::new();
    let announced = Arc::new(Mutex::new(Vec::new()));
    let reader = open_bridge(
        &transport,
        "c1".to_string(),
        "/v0/x".to_string(),
        Recorder(Arc::clone(&announced)),
        &bridge,
    )
    .await
    .expect("the stream must open");

    let torn_down = Arc::new(AtomicBool::new(false));
    let outgoing = StubConnection::new("local", Arc::clone(&torn_down));

    retire_streams_and_teardown(&bridge, &outgoing).await;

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

// ── The lock discipline of a switch (finding B) ──────────────────────────

/// The whole of finding B, stated as a test.
///
/// A switch's `prepare` step dials the new peer, and a peer that accepts a
/// connection and then stalls makes it take forever. It used to run under
/// `active`'s WRITE lock — so tokio's fair `RwLock` parked every subsequent
/// reader behind the waiting writer, and every `quiver://` request and every
/// `ws_open` in the app hung, past every timeout, until the app was killed.
///
/// Here `prepare` never resolves, and the manager must stay readable
/// throughout. Move the `active.write()` in `switch_to` back above
/// `prepare.await` and this stops finishing.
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
                .switch_to(async {
                    std::future::pending::<()>().await;
                    unreachable!("a stalled peer never answers")
                })
                .await
        }
    });

    // Give the switch a chance to reach (and park in) its prepare step
    // before reading, so the read really does race a switch in flight.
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
        .switch_to(async { Err(Error::ConnectionNotFound("nope".into())) })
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
        h.manager.switch_to(async { Ok(next) }).await.unwrap();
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
        .switch_to(async {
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

// ── The exit path ────────────────────────────────────────────────────────

/// Quitting the app must reap what the app started. `lib.rs`'s `RunEvent`
/// handler has nothing to reach the active connection with but this, and
/// before it existed the local daemon simply outlived every session.
///
/// It runs twice on the normal path — `ExitRequested` then `Exit` — which is
/// safe because everything it reaches is idempotent; the handle only comes out
/// of its slot once (`sidecar::tests::a_spawned_child_is_taken_exactly_once`).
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

/// Quitting while a switch is still dialling must not hang the app. The switch
/// holds `switching` for its whole duration and a stalled peer holds it for
/// the health timeout — so `shutdown` deliberately does not take it, and takes
/// a read lock on a connection no writer can be holding.
///
/// Make `shutdown` wait on `switching` (or on `active.write()`) and this stops
/// finishing: the quit would sit behind a peer that never answers.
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
                .switch_to(async {
                    std::future::pending::<()>().await;
                    unreachable!("a stalled peer never answers")
                })
                .await
        }
    });

    // Let the switch reach its prepare step, so the quit really does race a
    // switch in flight.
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

#[tokio::test]
async fn two_switches_do_not_interleave() {
    let manager = Arc::new(manager_with(StubConnection::boxed(
        "local",
        Arc::new(AtomicBool::new(false)),
    )));
    knows(&manager, "a");
    knows(&manager, "b");
    let log = Arc::new(Mutex::new(Vec::<String>::new()));

    let switch = |id: &'static str| {
        let manager = Arc::clone(&manager);
        let log = Arc::clone(&log);
        async move {
            manager
                .switch_to(async move {
                    log.lock().unwrap().push(format!("enter {id}"));
                    tokio::task::yield_now().await;
                    tokio::task::yield_now().await;
                    log.lock().unwrap().push(format!("leave {id}"));
                    Ok(StubConnection::boxed(id, Arc::new(AtomicBool::new(false))))
                })
                .await
        }
    };

    let (a, b) = tokio::join!(switch("a"), switch("b"));
    a.expect("switch a must succeed");
    b.expect("switch b must succeed");

    let log = log.lock().unwrap().clone();
    assert!(
        log == ["enter a", "leave a", "enter b", "leave b"]
            || log == ["enter b", "leave b", "enter a", "leave a"],
        "switches must not interleave; got {log:?}"
    );
}

//! Listener lifecycle: restarts, refreshes, cache wipes and teardown.

use super::*;

#[tokio::test]
async fn starting_clears_the_projection_and_closes_both_streams() {
    let rig = rig();
    let _l = rig.ready().await;
    let arrow = rig.api.wait_stream("/v0/arrow", 0).await;
    let runtime = rig.api.wait_stream("/v0/runtime", 0).await;
    rig.backend.emit_status(ConnectionStatus::Starting);
    rig.wait_status(ConnectionStatus::Starting).await;
    assert!(rig.arrows.entries().is_empty());
    wait_dropped(&arrow).await;
    wait_dropped(&runtime).await;
}

struct Parked {
    reached: Arc<Notify>,
    release: Arc<Notify>,
}

fn park_the_connections_of(rig: &Rig) -> Parked {
    let parked = Parked {
        reached: Arc::new(Notify::new()),
        release: Arc::new(Notify::new()),
    };
    let (reached, release) = (parked.reached.clone(), parked.release.clone());
    rig.backend.set_get_connections(move || {
        let (reached, release) = (reached.clone(), release.clone());
        async move {
            reached.notify_one();
            release.notified().await;
            Ok(ConnectionsSnapshot {
                connections: vec![local_connection()],
                active_id: "local".into(),
            })
        }
    });
    parked
}

async fn let_the_tasks_run() {
    for _ in 0..30 {
        tokio::task::yield_now().await;
    }
}

#[tokio::test]
async fn a_ready_superseded_by_starting_while_connections_were_in_flight_is_dropped() {
    let rig = rig();
    let _l = rig.setup(None, true).await;
    rig.api.wait_stream("/v0/runtime", 0).await;
    rig.backend.emit_status(ConnectionStatus::Starting);
    rig.wait_status(ConnectionStatus::Starting).await;
    let parked = park_the_connections_of(&rig);
    rig.backend.emit_status(ConnectionStatus::Ready);
    parked.reached.notified().await;
    rig.backend.emit_status(ConnectionStatus::Starting);
    rig.wait_status(ConnectionStatus::Starting).await;
    let_the_tasks_run().await;
    parked.release.notify_one();
    let_the_tasks_run().await;
    assert_eq!(rig.status.status(), ConnectionStatus::Starting);
    assert_eq!(
        rig.api.open_count("/v0/runtime"),
        1,
        "only the boot adoption's stream was ever opened"
    );
}

#[tokio::test]
async fn a_ready_that_is_late_does_not_hide_that_the_connection_was_lost() {
    let rig = rig();
    let _l = rig.ready().await;
    let parked = park_the_connections_of(&rig);
    rig.backend.emit_status(ConnectionStatus::Ready);
    parked.reached.notified().await;
    rig.backend.emit_status(ConnectionStatus::Disconnected);
    rig.wait_status(ConnectionStatus::Disconnected).await;
    parked.release.notify_one();
    let_the_tasks_run().await;
    assert_eq!(rig.status.status(), ConnectionStatus::Disconnected);
}

#[tokio::test]
async fn a_disconnected_status_says_why_and_keeps_the_arrows() {
    let rig = rig();
    let _l = rig.ready().await;
    let problem = AddressProblem::OnlyOverHttps { host: "h".into() };
    rig.backend.set_problem(problem.clone());
    rig.backend.emit_status(ConnectionStatus::Disconnected);
    rig.wait_status(ConnectionStatus::Disconnected).await;
    assert_eq!(rig.status.problem(), Some(problem));
    assert_eq!(rig.arrows.entries().len(), 1);
}

#[tokio::test]
async fn re_reads_open_details_and_collections_when_core_refreshes_a_manifest() {
    let rig = rig();
    let _l = rig.ready().await;
    let refreshed = rig
        .api
        .wait_stream("/v0/arrow?user_installed=false", 0)
        .await;
    refreshed.send_json(json!({"event": "upserted", "namespace": "other@1"}));
    let mut rx = rig.queries.subscribe();
    while rig.queries.epoch(&collection_key("c")) == 0 {
        rx.changed().await.unwrap();
    }
    assert_eq!(rig.queries.epoch(&arrow_detail_key("x@1")), 1);
}

/// A daemon swap (self-update, crash and respawn) leaves the status at ready, so nothing flips it and no
/// feed re-reads on its own: the socket's reconnect is the only signal that every read the old daemon
/// answered (Home, followed collections, open details and collections) is stale. Observed against a real
/// daemon: the arrow overlay re-converged, the per-daemon reads did not.
#[tokio::test]
async fn a_reconnect_re_reads_everything_the_old_daemon_answered() {
    let rig = rig();
    let _l = rig.ready().await;
    let refreshed = rig
        .api
        .wait_stream("/v0/arrow?user_installed=false", 0)
        .await;
    refreshed.send_json(json!({"reconnected": true}));
    let mut rx = rig.queries.subscribe();
    while rig.queries.epoch(&collection_key("c")) == 0 {
        rx.changed().await.unwrap();
    }
    assert_eq!(rig.queries.epoch(&arrow_detail_key("x@1")), 1);
    assert_eq!(rig.queries.epoch(&home_key()), 1);
    assert_eq!(rig.queries.epoch(&followed_collections_key()), 1);
}

/// The other half: a manifest the daemon refreshed re-reads only the screens that showed that manifest.
#[tokio::test]
async fn a_refreshed_manifest_leaves_home_and_followed_collections_alone() {
    let rig = rig();
    let _l = rig.ready().await;
    let refreshed = rig
        .api
        .wait_stream("/v0/arrow?user_installed=false", 0)
        .await;
    refreshed.send_json(json!({"event": "upserted", "namespace": "other@1"}));
    let mut rx = rig.queries.subscribe();
    while rig.queries.epoch(&collection_key("c")) == 0 {
        rx.changed().await.unwrap();
    }
    assert_eq!(rig.queries.epoch(&home_key()), 0);
    assert_eq!(rig.queries.epoch(&followed_collections_key()), 0);
}

#[tokio::test]
async fn does_not_subscribe_to_manifest_refreshes_without_a_query_client() {
    let rig = rig();
    let _l = rig.setup(None, false).await;
    rig.api.wait_stream("/v0/runtime", 0).await;
    assert_eq!(rig.api.open_count("/v0/arrow?user_installed=false"), 0);
}

#[tokio::test]
async fn re_reads_open_details_when_core_announces_a_row_it_changed() {
    let rig = rig();
    let _l = rig.ready().await;
    let arrow = rig.api.wait_stream("/v0/arrow", 0).await;
    arrow.send_json(json!({"event": "upserted", "namespace": "a@v1", "name": "A"}));
    let mut rx = rig.queries.subscribe();
    while rig.queries.epoch(&arrow_detail_key("a@v1")) == 0 {
        rx.changed().await.unwrap();
    }
    assert!(rig.api.calls_to(Method::Get, LIST) >= 1);
}

#[tokio::test]
async fn a_failed_seed_marks_the_catalog_errored() {
    let rig = rig();
    rig.api.route_error(Method::Get, LIST, 500, "boom");
    let _l = rig.setup(None, true).await;
    rig.wait_arrows(|a| a.catalog() == crate::store::CatalogStatus::Error)
        .await;
}

#[tokio::test]
async fn wipes_the_cache_when_the_stored_version_differs_before_anything_starts() {
    let rig = rig();
    rig.kv.set(CACHE_VERSION_KEY, "ancient").unwrap();
    rig.cache
        .upsert(crate::persistence::entity_cache::tests::rec(
            "local", "stale@1",
        ));
    rig.api.set_reachable(false);
    let _l = rig.setup(None, true).await;
    assert!(rig.cache.arrows_for("local").is_empty());
    assert_eq!(
        rig.kv.get(CACHE_VERSION_KEY).unwrap().as_deref(),
        Some(QUIVER_CACHE_VERSION)
    );
}

#[tokio::test]
async fn dropping_the_listeners_closes_the_streams() {
    let rig = rig();
    let listeners = rig.ready().await;
    let runtime = rig.api.wait_stream("/v0/runtime", 0).await;
    drop(listeners);
    wait_dropped(&runtime).await;
}

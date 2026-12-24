//! Listener lifecycle: restarts, refreshes, cache wipes and teardown.

use crate::arrow_details::removal::Removal;
use tokio::sync::Semaphore;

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

const ANNOUNCING_AND_STARTING: u32 = 2;

struct Parked {
    asked: Arc<Semaphore>,
    release: Arc<Semaphore>,
    answered: Arc<Semaphore>,
}

impl Parked {
    async fn connections_of(rig: &mut Rig) -> Self {
        rig.announced.recv().await.unwrap();
        let [asked, release, answered] = [(); 3].map(|()| Arc::new(Semaphore::new(0)));
        let parked = Self {
            asked: asked.clone(),
            release: release.clone(),
            answered: answered.clone(),
        };
        rig.backend.set_get_connections(move || {
            let (asked, release, answered) = (asked.clone(), release.clone(), answered.clone());
            async move {
                asked.add_permits(1);
                release.acquire().await.unwrap().forget();
                answered.add_permits(1);
                Ok(ConnectionsSnapshot {
                    connections: vec![local_connection()],
                    active_id: "local".into(),
                })
            }
        });
        parked
    }

    async fn wait_until_asked(&self) {
        let asked = self.asked.acquire_many(ANNOUNCING_AND_STARTING).await;
        asked.unwrap().forget();
    }

    async fn answer(&self) {
        self.release.add_permits(ANNOUNCING_AND_STARTING as usize);
        let answered = self.answered.acquire_many(ANNOUNCING_AND_STARTING).await;
        answered.unwrap().forget();
    }
}

#[tokio::test]
async fn a_ready_superseded_by_starting_while_connections_were_in_flight_is_dropped() {
    let mut rig = rig();
    let _l = rig.ready().await;
    let parked = Parked::connections_of(&mut rig).await;
    rig.backend.emit_status(ConnectionStatus::Ready);
    parked.wait_until_asked().await;
    rig.backend.emit_status(ConnectionStatus::Starting);
    rig.wait_status(ConnectionStatus::Starting).await;
    parked.answer().await;
    assert_eq!(rig.status.status(), ConnectionStatus::Starting);
    assert_eq!(
        rig.api.open_count("/v0/runtime"),
        1,
        "only the boot adoption's stream was ever opened"
    );
}

#[tokio::test]
async fn a_ready_that_is_late_does_not_hide_that_the_connection_was_lost() {
    let mut rig = rig();
    let _l = rig.ready().await;
    let parked = Parked::connections_of(&mut rig).await;
    rig.backend.emit_status(ConnectionStatus::Ready);
    parked.wait_until_asked().await;
    rig.backend.emit_status(ConnectionStatus::Disconnected);
    rig.wait_status(ConnectionStatus::Disconnected).await;
    parked.answer().await;
    rig.api.wait_stream("/v0/runtime", 1).await;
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

#[tokio::test]
async fn a_lost_connection_ends_the_removals_that_wait() {
    let rig = rig();
    let _l = rig.ready().await;
    rig.arrows
        .begin_removal("a@v1", Removal::Uninstall)
        .unwrap();
    rig.backend.emit_status(ConnectionStatus::Disconnected);
    rig.wait_status(ConnectionStatus::Disconnected).await;
    assert!(!rig.arrows.is_being_removed("a@v1"));
}

#[tokio::test]
async fn another_host_ends_the_removals_that_wait() {
    let rig = rig();
    let _l = rig.ready().await;
    rig.arrows
        .begin_removal("a@v1", Removal::Uninstall)
        .unwrap();
    rig.backend.emit_connections(ConnectionsSnapshot {
        connections: vec![local_connection()],
        active_id: "lab".into(),
    });
    rig.wait_arrows(|arrows| arrows.entry("a@v1").is_none())
        .await;
    assert!(!rig.arrows.is_being_removed("a@v1"));
}

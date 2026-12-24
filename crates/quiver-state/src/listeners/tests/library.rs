use super::*;
use crate::core_api::fake_examples::ARROW_UPSERTED;
use crate::library::tree::fixtures::{folder, tree};
use crate::library::tree::{LibraryTree, TreeNode};
use crate::store::CatalogStatus;

const REMOTE: &str = "remote-1";
const CROWBAR: &str = "github.com/char2cs/crowbar@stable";
const CROWBAR_NIGHTLY: &str = "github.com/char2cs/crowbar@nightly";

fn example_library(selector: &str) -> serde_json::Value {
    let example = include_str!("../../../tests/fixtures/contract/arrow_list.json");
    let mut library: serde_json::Value = serde_json::from_str(example).unwrap();
    library[0]["versions"][0]["ref"] = selector.into();
    library
}

async fn wait_library(
    rig: &Rig,
    wanted: &LibraryTree,
) {
    let mut changes = rig.library.store().subscribe();
    while rig.library.store().snapshot() != *wanted {
        changes.changed().await.unwrap();
    }
}

fn on_remote() -> ConnectionsSnapshot {
    let remote = ConnectionConfig {
        id: REMOTE.into(),
        name: "R".into(),
        kind: ConnectionKind::Remote,
        url: Some("http://h:7070".into()),
        api_version: "v0".into(),
    };
    ConnectionsSnapshot {
        connections: vec![local_connection(), remote],
        active_id: REMOTE.into(),
    }
}

#[tokio::test]
async fn a_complete_read_fills_the_library_of_the_host_it_came_from() {
    let rig = rig();
    let _l = rig.ready().await;
    wait_library(&rig, &tree(vec![TreeNode::arrow("a@v1")])).await;
}

#[tokio::test]
async fn an_arrow_that_replaces_another_stays_in_its_folder() {
    let rig = rig();
    let _l = rig.ready().await;
    rig.library.store().set(tree(vec![folder("f", &["a@v1"])]));
    let arrow = rig.api.wait_stream("/v0/arrow", 0).await;
    arrow.send_json(json!({
        "event": "upserted", "namespace": "a@nightly", "name": "A", "version": "2", "replaces": "a@v1"
    }));
    wait_library(&rig, &tree(vec![folder("f", &["a@nightly"])])).await;
}

#[tokio::test]
async fn a_read_that_failed_takes_nothing_out_of_the_library() {
    let rig = rig();
    rig.api.route_error(Method::Get, LIST, 500, "boom");
    let _l = rig.setup(None, true).await;
    rig.wait_arrows(|arrows| arrows.catalog() == CatalogStatus::Error)
        .await;
    let kept = tree(vec![folder("f", &["a@v1"])]);
    rig.library.store().set(kept.clone());
    let arrow = rig.api.wait_stream("/v0/arrow", 0).await;
    arrow.send_json(json!({"event": "upserted", "namespace": "b", "name": "B", "version": "1"}));
    rig.wait_arrows(|arrows| arrows.entry("b").is_some()).await;
    assert_eq!(rig.library.store().snapshot(), kept);
}

#[tokio::test]
async fn another_host_shows_its_own_library_and_none_of_the_arrows_of_the_last() {
    let rig = rig();
    let _l = rig.ready().await;
    let local = tree(vec![TreeNode::arrow("a@v1")]);
    wait_library(&rig, &local).await;
    rig.backend.emit_status(ConnectionStatus::Starting);
    rig.wait_status(ConnectionStatus::Starting).await;
    rig.backend.set_connections(on_remote());
    rig.backend.emit_connections(on_remote());
    wait_library(&rig, &LibraryTree::empty(REMOTE)).await;
    assert_eq!(rig.arrows.with_status(), (CatalogStatus::Loading, vec![]));
    rig.library.enter("local");
    assert_eq!(rig.library.store().snapshot(), local);
}

#[tokio::test]
async fn an_extension_is_never_listed_beside_its_app_even_when_the_app_is_replaced() {
    let rig = rig();
    rig.api.route(Method::Get, LIST, example_library("stable"));
    let _l = rig.setup(None, true).await;
    rig.wait_arrows(|arrows| arrows.catalog() == CatalogStatus::Ready)
        .await;
    assert!(rig.library.store().snapshot().holds(CROWBAR));
    let arrow = rig.api.wait_stream("/v0/arrow", 0).await;
    rig.api.route(Method::Get, LIST, example_library("nightly"));
    arrow.send_text(ARROW_UPSERTED);
    let mut changes = rig.library.store().subscribe();
    while !rig.library.store().snapshot().holds(CROWBAR_NIGHTLY) {
        changes.changed().await.unwrap();
    }
    let shown = rig.library.store().snapshot();
    assert!(!shown.holds(CROWBAR));
    assert!(!shown.holds("github.com/acme/crowbar-jira@stable"));
}

use std::time::Duration;

use super::*;
use crate::arrow_details::removal::Removal;
use crate::core_api::fake_examples::ARROW_UPSERTED;
use crate::core_api::ApiResult;
use crate::domain::LOCAL_CONNECTION_ID;
use crate::library::tree::fixtures::{counted, folder, tree};
use crate::library::tree::{LibraryTree, TreeNode};
use crate::store::CatalogStatus;

const LONGEST_WAIT: Duration = Duration::from_secs(10);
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

fn on_this_computer() -> ConnectionsSnapshot {
    ConnectionsSnapshot {
        connections: vec![local_connection()],
        active_id: "local".into(),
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

async fn wait_answered(rig: &Rig) -> u64 {
    let answered = rig.wait_arrows(|arrows| {
        arrows.read_answered_by(LOCAL_CONNECTION_ID) == Some(arrows.reads_begun())
    });
    let answered = tokio::time::timeout(LONGEST_WAIT, answered).await;
    assert_eq!(answered, Ok(()), "a read was never answered");
    rig.arrows.reads_begun()
}

#[tokio::test]
async fn a_read_is_begun_before_it_asks_and_answered_when_it_is_listed() {
    let rig = rig();
    let _l = rig.ready().await;
    let before = wait_answered(&rig).await;
    let (tell, mut asked) = mpsc::unbounded_channel();
    let arrows = rig.arrows.clone();
    rig.api.route_fn(Method::Get, LIST, move |_| {
        let answered = arrows.read_answered_by(LOCAL_CONNECTION_ID);
        tell.send((arrows.reads_begun(), answered)).unwrap();
        async {
            let data = Some(example_library("v1"));
            Ok(ApiResult { status: 200, data })
        }
    });
    rig.arrows.refresh_catalog();
    assert_eq!(asked.recv().await, Some((before + 1, Some(before))));
    assert_eq!(wait_answered(&rig).await, before + 1);
}

#[tokio::test]
async fn a_read_that_failed_answers_nothing() {
    let rig = rig();
    let _l = rig.ready().await;
    let before = wait_answered(&rig).await;
    rig.api.route_error(Method::Get, LIST, 500, "boom");
    rig.arrows.refresh_catalog();
    rig.wait_arrows(|arrows| arrows.catalog() == CatalogStatus::Error)
        .await;
    let answered = rig.arrows.read_answered_by(LOCAL_CONNECTION_ID);
    assert_eq!(
        (rig.arrows.reads_begun(), answered),
        (before + 1, Some(before))
    );
}

#[tokio::test]
async fn a_removal_the_row_never_tells_of_ends_with_the_next_read_well_or_not() {
    for is_answered in [true, false] {
        let rig = rig();
        let _l = rig.ready().await;
        wait_answered(&rig).await;
        let begun = rig.arrows.begin_removal("a@v1", Removal::RemoveFromLibrary);
        rig.arrows.removal_accepted(begun.unwrap());
        if !is_answered {
            rig.api.route_error(Method::Get, LIST, 500, "boom");
        }
        rig.arrows.refresh_catalog();
        let ended = rig.wait_arrows(|arrows| !arrows.is_being_removed("a@v1"));
        let ended = tokio::time::timeout(LONGEST_WAIT, ended).await;
        assert_eq!(ended, Ok(()), "the removal never ended");
        assert!(rig.arrows.entry("a@v1").is_some());
    }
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

const DOWNLOADS: &str = "/v0/download";

fn versions(selectors: &[&str]) -> serde_json::Value {
    let versions: Vec<_> = selectors
        .iter()
        .map(|selector| json!({"ref": selector, "resolved_ref": "1", "state": "ready"}))
        .collect();
    json!([{"namespace": "a", "name": "A", "versions": versions}])
}

fn queue_with_the_switch(stage: &str) -> serde_json::Value {
    json!({"event": "queue", "paused": false, "jobs": [{
        "id": "j", "namespace": "a@v0", "verb": "switch", "stage": stage,
        "switch_to": "a@v1", "target_ref": "1", "position": null
    }]})
}

fn arrange(
    rig: &Rig,
    nodes: Vec<TreeNode>,
) {
    rig.library.enter("local");
    rig.library.edit(|library| library.nodes = nodes);
}

async fn wait_jobs(
    rig: &Rig,
    count: usize,
) {
    let mut queue = rig.downloads.store().subscribe();
    while rig.downloads.of("local").queue.jobs.len() != count {
        queue.changed().await.unwrap();
    }
}

#[tokio::test]
async fn a_version_switched_before_desktop_started_keeps_its_folder() {
    let rig = rig();
    arrange(&rig, vec![folder("f", &["a@v0"]), TreeNode::arrow("b")]);
    let _l = rig.ready().await;
    wait_library(&rig, &tree(vec![folder("f", &["a@v1"])])).await;
}

#[tokio::test]
async fn a_version_switched_while_the_connection_was_lost_keeps_its_folder() {
    let rig = rig();
    arrange(&rig, vec![folder("f", &["a@v1"])]);
    let _l = rig.ready().await;
    rig.api.route(Method::Get, LIST, versions(&["v2"]));
    let arrow = rig.api.wait_stream("/v0/arrow", 0).await;
    arrow.send_json(json!({"reconnected": true}));
    wait_library(&rig, &tree(vec![folder("f", &["a@v2"])])).await;
}

#[tokio::test]
async fn a_version_switched_while_another_host_was_shown_keeps_its_folder() {
    let rig = rig();
    arrange(&rig, vec![folder("f", &["a@v1"])]);
    let _l = rig.ready().await;
    for (active, snapshot) in [(REMOTE, on_remote()), ("local", on_this_computer())] {
        rig.backend.emit_status(ConnectionStatus::Starting);
        rig.backend.set_connections(snapshot.clone());
        rig.backend.emit_connections(snapshot);
        rig.api.set_active_host(active);
        rig.api.route(Method::Get, LIST, versions(&["v2"]));
        rig.backend.emit_status(ConnectionStatus::Ready);
        rig.wait_arrows(|arrows| arrows.catalog() == CatalogStatus::Ready)
            .await;
    }
    wait_library(&rig, &tree(vec![folder("f", &["a@v2"])])).await;
}

#[tokio::test]
async fn a_finished_switch_leads_to_the_right_version_when_there_are_more() {
    let rig = rig();
    let beside = ["a@v1", "a@v2"].map(TreeNode::arrow);
    let nodes = [vec![folder("f", &["a@v0"])], beside.to_vec()].concat();
    arrange(&rig, nodes);
    rig.api.route(Method::Get, LIST, versions(&["v1", "v2"]));
    rig.api.answer_downloads(&queue_with_the_switch("done"));
    let _l = rig.ready().await;
    let expected = tree(vec![folder("f", &["a@v1"]), TreeNode::arrow("a@v2")]);
    wait_library(&rig, &counted(expected)).await;
}

#[tokio::test]
async fn a_switch_that_was_half_done_is_followed_when_its_job_ends() {
    let rig = rig();
    let before = vec![folder("f", &["a@v0"]), TreeNode::arrow("a@v1")];
    arrange(&rig, before.clone());
    rig.api
        .answer_downloads(&queue_with_the_switch("installing"));
    let _l = rig.ready().await;
    wait_jobs(&rig, 1).await;
    assert_eq!(rig.library.store().snapshot(), tree(before));
    let downloads = rig.api.wait_stream(DOWNLOADS, 0).await;
    downloads.send_json(queue_with_the_switch("done"));
    wait_library(&rig, &counted(tree(vec![folder("f", &["a@v1"])]))).await;
}

enum Lost {
    Arrows,
    DownloadsFirst,
    ArrowsFirst,
}

fn plain_queue(jobs: serde_json::Value) -> serde_json::Value {
    json!({"event": "queue", "paused": false, "jobs": jobs})
}

#[tokio::test]
async fn a_switch_of_a_newer_core_is_followed_whichever_stream_comes_back_first() {
    let reconnected = json!({"reconnected": true});
    for lost in [Lost::Arrows, Lost::DownloadsFirst, Lost::ArrowsFirst] {
        let rig = rig();
        arrange(&rig, vec![folder("f", &["a@v0"]), TreeNode::arrow("b")]);
        rig.api.route(Method::Get, LIST, versions(&["v0", "v1"]));
        rig.api.answer_downloads(&plain_queue(json!([])));
        let _l = rig.ready().await;
        let before = tree(vec![folder("f", &["a@v0"]), TreeNode::arrow("a@v1")]);
        wait_library(&rig, &before).await;
        let (arrow, downloads) = (
            rig.api.wait_stream("/v0/arrow", 0).await,
            rig.api.wait_stream(DOWNLOADS, 0).await,
        );
        rig.api.route(Method::Get, LIST, versions(&["v1"]));
        rig.api
            .route(Method::Get, DOWNLOADS, queue_with_the_switch("done"));
        match lost {
            Lost::Arrows => arrow.send_json(reconnected.clone()),
            Lost::DownloadsFirst => {
                downloads.send_json(reconnected.clone());
                downloads.send_json(queue_with_the_switch("done"));
                wait_jobs(&rig, 1).await;
                arrow.send_json(reconnected.clone());
            }
            Lost::ArrowsFirst => {
                arrow.send_json(reconnected.clone());
                wait_jobs(&rig, 1).await;
                downloads.send_json(reconnected.clone());
                downloads.send_json(queue_with_the_switch("done"));
            }
        }
        let after = counted(tree(vec![folder("f", &["a@v1"])]));
        wait_library(&rig, &after).await;
    }
}

#[tokio::test]
async fn a_switch_that_failed_halfway_leaves_the_arrow_where_it_was_with_its_values() {
    let rig = rig();
    let before = tree(vec![folder("f", &["a@v0"])]);
    arrange(&rig, before.nodes.clone());
    rig.api.route(Method::Get, LIST, versions(&["v0"]));
    rig.api
        .answer_downloads(&queue_with_the_switch("installing"));
    let _l = rig.ready_with("a@v0").await;
    wait_jobs(&rig, 1).await;
    rig.saved
        .start_saving("local", "a@v0")
        .save(&port(), "1")
        .await
        .unwrap();
    let saved = rig.saved.of("local", "a@v0");
    let arrow = rig.api.wait_stream("/v0/arrow", 0).await;
    arrow.send_json(json!({"event": "removed", "namespace": "a@v0"}));
    arrow.send_json(json!({"event": "upserted", "namespace": "a@v1", "name": "A", "version": "1"}));
    rig.wait_arrows(|arrows| arrows.entry("a@v1").is_some())
        .await;
    let reads = rig.api.calls_to(Method::Get, LIST);
    let downloads = rig.api.wait_stream(DOWNLOADS, 0).await;
    downloads.send_json(queue_with_the_switch("failed"));
    rig.wait_arrows(|arrows| arrows.entry("a@v1").is_none())
        .await;
    assert_eq!(rig.api.calls_to(Method::Get, LIST), reads + 1);
    wait_library(&rig, &before).await;
    assert_eq!(rig.saved.of("local", "a@v0"), saved);
}

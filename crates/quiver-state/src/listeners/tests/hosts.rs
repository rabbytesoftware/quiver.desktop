use std::collections::BTreeSet;

use super::*;
use crate::saved_settings::SavedSettings;
use crate::saved_settings::{MemorySecrets, MemorySettingsFile};
use crate::store::CatalogStatus;

fn port_of(
    rig: &Rig,
    arrow: &str,
) -> Option<String> {
    rig.saved.of("local", arrow).values.remove("PORT")
}

const PLATFORM: &str = "/v0/system/platform";
const DOWNLOADS: &str = "/v0/download";

async fn wait_platform(
    host: &Host,
    wanted: &str,
) {
    let mut changes = host.store().subscribe();
    while host.platform().as_deref() != Some(wanted) {
        changes.changed().await.unwrap();
    }
}

#[tokio::test]
async fn a_ready_core_is_asked_for_its_platform_and_its_queue() {
    let rig = rig();
    rig.api
        .route(Method::Get, PLATFORM, json!({"platform": "linux/amd64"}));
    rig.api
        .answer_downloads(&json!({"paused": true, "jobs": []}));
    let _l = rig.ready().await;
    wait_platform(&rig.host, "linux/amd64").await;
    let mut changes = rig.downloads.store().subscribe();
    while !rig.downloads.of("local").queue.paused {
        changes.changed().await.unwrap();
    }
    assert_eq!(rig.api.open_count(DOWNLOADS), 1);
}

#[tokio::test]
async fn a_row_that_replaces_another_keeps_its_state_and_leads_from_the_old_name() {
    let rig = rig();
    let _l = rig.ready().await;
    rig.saved
        .start_saving("local", "a@v1")
        .save(&port(), "1")
        .await
        .unwrap();
    let arrow = rig.api.wait_stream("/v0/arrow", 0).await;
    rig.api.route(
        Method::Get,
        LIST,
        json!([{"namespace": "a", "name": "A", "versions": [
            {"ref": "nightly", "resolved_ref": "2", "state": "ready"}
        ]}]),
    );
    arrow.send_json(json!({
        "event": "upserted", "namespace": "a@nightly", "name": "A", "replaces": "a@v1"
    }));
    rig.wait_arrows(|a| a.entry("a@nightly").is_some_and(|e| e.version == "2"))
        .await;
    assert_eq!(
        rig.arrows.entry("a@nightly").unwrap().state,
        ArrowState::Ready
    );
    assert!(rig.arrows.entry("a@v1").is_none());
    assert_eq!(rig.arrows.successor("a@v1").as_deref(), Some("a@nightly"));
    wait_forgotten(&rig, "a@v1").await;
    assert_eq!(port_of(&rig, "a@nightly").as_deref(), Some("1"));
}

#[tokio::test]
async fn a_row_of_quiver_that_was_switched_is_no_longer_one_quiver_announced() {
    const OWN: &str = "github.com/rabbytesoftware/quiver.desktop";
    let rig = rig();
    let [stable, nightly] = ["stable", "nightly"].map(|channel| format!("{OWN}@{channel}"));
    for row in [&stable, &nightly] {
        rig.announced_rows.add(row);
    }
    let _l = rig.ready().await;
    let arrow = rig.api.wait_stream("/v0/arrow", 0).await;
    arrow.send_json(json!({
        "event": "upserted", "namespace": nightly, "name": "Quiver", "replaces": stable
    }));
    rig.wait_arrows(|arrows| arrows.successor(&stable).is_some())
        .await;
    assert_eq!(rig.announced_rows.list(), Vec::<String>::new());
}

#[tokio::test]
async fn an_arrow_that_leaves_the_library_takes_its_settings_with_it() {
    let rig = rig();
    let _l = rig.ready().await;
    rig.saved
        .start_saving("local", "a@v1")
        .save(&port(), "1")
        .await
        .unwrap();
    let arrow = rig.api.wait_stream("/v0/arrow", 0).await;
    arrow.send_json(json!({"event": "removed", "namespace": "a@v1"}));
    rig.wait_arrows(|a| a.entry("a@v1").is_none()).await;
    wait_forgotten(&rig, "a@v1").await;
}

#[tokio::test]
async fn a_switch_that_ended_while_desktop_was_away_moves_the_settings() {
    let rig = rig();
    remember(&rig, "local", &["a@v0"]).await;
    let mut changes = rig.saved.store().subscribe();
    let job = json!({
        "id": "j", "namespace": "a@v0", "verb": "switch", "stage": "done",
        "switch_to": "a@v1", "target_ref": "1", "position": null
    });
    rig.api
        .answer_downloads(&json!({"paused": false, "jobs": [job]}));
    let _l = rig.ready().await;
    while port_of(&rig, "a@v1").is_none() {
        changes.changed().await.unwrap();
    }
    assert_eq!(port_of(&rig, "a@v0"), None);
}

fn library(refs: &[&str]) -> serde_json::Value {
    let versions: Vec<_> = refs
        .iter()
        .map(|name| json!({"ref": name, "resolved_ref": "1", "state": "ready"}))
        .collect();
    json!([{"namespace": "a", "name": "A", "versions": versions}])
}

async fn remember(
    rig: &Rig,
    host: &str,
    arrows: &[&str],
) {
    let known: BTreeSet<String> = arrows.iter().map(ToString::to_string).collect();
    rig.saved.keep_library(host, &known, &[]).unwrap();
    for arrow in arrows {
        rig.saved
            .start_saving(host, arrow)
            .save(&port(), "1")
            .await
            .unwrap();
    }
}

async fn wait_forgotten(
    rig: &Rig,
    arrow: &str,
) {
    let mut changes = rig.saved.store().subscribe();
    while port_of(rig, arrow).is_some() {
        changes.changed().await.unwrap();
    }
}

#[tokio::test]
async fn only_a_complete_read_makes_the_library_ready_or_forgets_anything() {
    let rig = rig();
    remember(&rig, "local", &["a@v1", "a@v2", "b@gone"]).await;
    rig.api
        .answer_downloads(&json!({"paused": true, "jobs": []}));
    rig.api.route_error(Method::Get, LIST, 500, "boom");
    let _l = rig.setup(None, true).await;
    rig.wait_arrows(|a| a.catalog() == CatalogStatus::Error)
        .await;
    let mut queue = rig.downloads.store().subscribe();
    while !rig.downloads.of("local").queue.paused {
        queue.changed().await.unwrap();
    }
    let arrow = rig.api.wait_stream("/v0/arrow", 0).await;
    for name in ["a@v1", "a@v3"] {
        arrow.send_json(
            json!({"event": "upserted", "namespace": name, "name": "A", "version": "1"}),
        );
    }
    rig.wait_arrows(|a| a.entry("a@v3").is_some()).await;
    assert!(rig.arrows.entry("a@v1").is_some());
    assert_eq!(rig.arrows.catalog(), CatalogStatus::Error);
    for kept in ["a@v1", "a@v2", "b@gone"] {
        assert_eq!(port_of(&rig, kept).as_deref(), Some("1"));
    }
    rig.api
        .route(Method::Get, LIST, library(&["v1", "v2", "v3"]));
    rig.arrows.refresh_catalog();
    wait_forgotten(&rig, "b@gone").await;
    assert_eq!(rig.arrows.catalog(), CatalogStatus::Ready);
    for kept in ["a@v1", "a@v2"] {
        assert_eq!(port_of(&rig, kept).as_deref(), Some("1"));
    }
}

#[tokio::test]
async fn an_arrow_removed_while_desktop_was_away_is_forgotten_on_that_host_only() {
    let rig = rig();
    remember(&rig, "local", &["a@v1", "b@gone"]).await;
    remember(&rig, "another", &["b@gone"]).await;
    rig.saved
        .start_saving("local", "a@not-yet")
        .save(&port(), "1")
        .await
        .unwrap();
    rig.api
        .answer_downloads(&json!({"paused": false, "jobs": []}));
    let _l = rig.ready().await;
    wait_forgotten(&rig, "b@gone").await;
    assert_eq!(port_of(&rig, "a@v1").as_deref(), Some("1"));
    assert_eq!(port_of(&rig, "a@not-yet").as_deref(), Some("1"));
    let elsewhere = rig.saved.of("another", "b@gone");
    assert_eq!(elsewhere.values.get("PORT").map(String::as_str), Some("1"));
}

#[tokio::test]
async fn a_switch_to_a_host_that_does_not_answer_leaves_the_old_one_at_once() {
    let rig = rig();
    let _l = rig.ready().await;
    let remote = ConnectionConfig {
        id: "remote-1".into(),
        name: "R".into(),
        kind: ConnectionKind::Remote,
        url: Some("http://h:7070".into()),
        api_version: "v0".into(),
    };
    let mut changes = rig.host.store().subscribe();
    rig.backend.emit_status(ConnectionStatus::Starting);
    let switched = ConnectionsSnapshot {
        connections: vec![local_connection(), remote],
        active_id: "remote-1".into(),
    };
    rig.backend.set_connections(switched.clone());
    rig.backend.emit_connections(switched);
    rig.backend.emit_status(ConnectionStatus::Disconnected);
    while rig.host.id() != "remote-1" {
        changes.changed().await.unwrap();
    }
    assert_eq!(rig.host.platform(), None);
    rig.api.set_active_host("remote-1");
    rig.backend.emit_status(ConnectionStatus::Ready);
    rig.wait_status(ConnectionStatus::Ready).await;
    assert_eq!(rig.host.id(), "remote-1");
}

#[tokio::test]
async fn a_connect_ends_the_removal_that_quiver_closed_in() {
    let file = Arc::new(MemorySettingsFile::default());
    let open = || SavedSettings::new(file.clone(), Arc::new(MemorySecrets::default()));
    let mut rig = rig();
    rig.saved = open();
    let hosts = ["local", "removed"];
    for host in hosts {
        rig.saved
            .start_saving(host, "a@v1")
            .save(&port(), "1")
            .await
            .unwrap();
        rig.saved.begin_removal(host).unwrap();
    }
    rig.saved = open();
    let _l = rig.ready().await;
    rig.saved.clean_up_every_host().await.unwrap();
    assert_eq!(port_of(&rig, "a@v1").as_deref(), Some("1"));
    assert_eq!(file.lock()["local"]["being_removed"], false);
    assert!(!file.lock().contains_key("removed"));
}

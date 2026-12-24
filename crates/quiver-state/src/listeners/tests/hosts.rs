use super::*;
use crate::domain::{ArrowVariable, VariableType};

fn port() -> ArrowVariable {
    ArrowVariable {
        name: "PORT".into(),
        description: String::new(),
        var_type: VariableType::Number,
        default: None,
        values: None,
        min: None,
        max: None,
        sensitive: None,
    }
}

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
    rig.saved.save("local", "a@v1", &port(), "1").unwrap();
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
    assert_eq!(port_of(&rig, "a@nightly").as_deref(), Some("1"));
}

#[tokio::test]
async fn an_arrow_that_leaves_the_library_takes_its_settings_with_it() {
    let rig = rig();
    let _l = rig.ready().await;
    rig.saved.save("local", "a@v1", &port(), "1").unwrap();
    let arrow = rig.api.wait_stream("/v0/arrow", 0).await;
    arrow.send_json(json!({"event": "removed", "namespace": "a@v1"}));
    rig.wait_arrows(|a| a.entry("a@v1").is_none()).await;
    assert_eq!(port_of(&rig, "a@v1"), None);
}

#[tokio::test]
async fn a_switch_that_ended_while_desktop_was_away_moves_the_settings() {
    let rig = rig();
    rig.saved.save("local", "a@v0", &port(), "1").unwrap();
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

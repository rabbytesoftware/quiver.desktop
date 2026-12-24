use super::*;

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
}

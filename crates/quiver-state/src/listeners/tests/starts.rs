use super::*;

const MANIFEST: &str = "/v0/arrow/a%40v1/manifest";
const PLATFORM: &str = "/v0/system/platform";

fn manifest(steps: serde_json::Value) -> serde_json::Value {
    let lifecycle = json!({
        "install": [], "update": [], "execute": steps, "stop": [], "uninstall": []
    });
    json!({"namespace": "a", "name": "A", "targets": {"plan9/mips": {
        "requirements": {"cpu_cores": 1, "memory_gb": 1, "disk_gb": 1}, "lifecycle": lifecycle
    }}})
}

fn serve() -> serde_json::Value {
    json!([{"type": "run", "title": "", "command": "serve", "elevated": false, "timeout": ""}])
}

fn listed(version: &str) -> serde_json::Value {
    json!([{"namespace": "a", "name": "A", "description": "", "tags": null,
            "versions": [{"ref": "v1", "resolved_ref": version, "state": "ready"}]}])
}

fn rig_on(platform: &str) -> Rig {
    let rig = rig();
    rig.api
        .route(Method::Get, PLATFORM, json!({ "platform": platform }));
    rig
}

fn startable(arrows: &ArrowStore) -> Option<bool> {
    arrows.entry("a@v1").and_then(|row| row.startable)
}

#[tokio::test]
async fn a_row_can_start_when_its_manifest_has_steps_for_the_host() {
    for (platform, steps, expected) in [
        ("plan9/mips", serve(), true),
        ("plan9/mips", json!([]), false),
        ("linux/riscv", serve(), false),
    ] {
        let rig = rig_on(platform);
        rig.api.route(Method::Get, MANIFEST, manifest(steps));
        let _l = rig.ready().await;
        rig.wait_arrows(|arrows| startable(arrows).is_some()).await;
        assert_eq!(startable(&rig.arrows), Some(expected), "{platform}");
    }
}

#[tokio::test]
async fn a_manifest_is_read_once_for_each_version() {
    let rig = rig_on("plan9/mips");
    rig.api.route(Method::Get, MANIFEST, manifest(serve()));
    let _l = rig.ready().await;
    rig.wait_arrows(|arrows| startable(arrows) == Some(true))
        .await;
    rig.arrows.refresh_catalog();
    rig.api.wait_calls(Method::Get, LIST, 2).await;

    rig.api.route(Method::Get, MANIFEST, manifest(json!([])));
    rig.api.route(Method::Get, LIST, listed("2"));
    rig.arrows.refresh_catalog();
    rig.wait_arrows(|arrows| startable(arrows) == Some(false))
        .await;
    assert_eq!(rig.api.calls_to(Method::Get, MANIFEST), 2);
}

#[tokio::test]
async fn a_manifest_that_could_not_be_read_is_asked_for_again_on_a_new_connection() {
    let rig = rig_on("plan9/mips");
    rig.api.route_error(Method::Get, MANIFEST, 500, "disk");
    let _l = rig.ready().await;
    rig.api.wait_call(Method::Get, MANIFEST).await;
    assert_eq!(startable(&rig.arrows), None);
    rig.api.route(Method::Get, MANIFEST, manifest(serve()));
    let arrow = rig.api.wait_stream("/v0/arrow", 0).await;
    arrow.send_json(json!({"reconnected": true}));
    rig.wait_arrows(|arrows| startable(arrows) == Some(true))
        .await;
}

#[tokio::test]
async fn a_row_that_is_hidden_during_its_switch_stays_so_when_its_manifest_is_read() {
    const NEXT: &str = "a@nightly";
    let rig = rig_on("plan9/mips");
    let of_next = "/v0/arrow/a%40nightly/manifest";
    for path in [MANIFEST, of_next] {
        rig.api.route(Method::Get, path, manifest(serve()));
    }
    let _l = rig.ready().await;
    rig.saved
        .begin_switch(LOCAL_CONNECTION_ID, "a@v1", NEXT)
        .unwrap();
    let mut shown = rig.arrows.store().subscribe();
    let arrow = rig.api.wait_stream("/v0/arrow", 0).await;
    arrow.send_json(json!({
        "event": "upserted", "namespace": NEXT, "name": "A", "version": "1"
    }));
    let is_read = || {
        let row = rig.cache.arrow(LOCAL_CONNECTION_ID, NEXT);
        row.is_some_and(|row| row.start.is_some())
    };
    while !is_read() {
        shown.changed().await.unwrap();
    }
    arrow.send_json(json!({"event": "upserted", "namespace": "b", "name": "B", "version": "1"}));
    while rig.arrows.entry("b").is_none() {
        shown.changed().await.unwrap();
    }
    assert!(rig.arrows.entry(NEXT).is_none());
}

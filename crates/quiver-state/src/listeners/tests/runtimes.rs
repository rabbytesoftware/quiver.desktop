use super::rig::NOW;
use super::*;
use crate::domain::{DownloadState, StepDownload};
use crate::downloads::{EndedRun, UnderWay};

const RUNTIMES: &str = "/v0/runtime";
const B: &str = "b@v1";

fn loading(
    row: &str,
    received: u64,
) -> serde_json::Value {
    json!({"namespace": row, "state": "installing", "active_run": {
        "method": "_install", "variables": {"REF": "v1"}, "steps": [{
            "index": 0, "title": "", "status": "running", "type": "fetch",
            "download": {"state": "loading", "place": 0, "received": received, "total": 100}
        }]
    }})
}

fn installed(row: &str) -> serde_json::Value {
    json!({"namespace": row, "state": "ready", "last_return": {
        "execution_id": "1", "method": "_install", "outcome": "success",
        "variables": {}, "steps": []
    }})
}

async fn wait_under_way(
    rig: &Rig,
    is_so: impl Fn(&UnderWay) -> bool,
) -> UnderWay {
    let mut changes = rig.downloads.store().subscribe();
    loop {
        let now = rig.downloads.of(LOCAL_CONNECTION_ID).under_way;
        if is_so(&now) {
            return now;
        }
        changes.changed().await.unwrap();
    }
}

#[tokio::test]
async fn what_core_already_does_is_read_when_the_desktop_connects() {
    let rig = rig();
    rig.api.route(
        Method::Get,
        RUNTIMES,
        json!([loading(B, 40), installed("a@v1")]),
    );
    let _l = rig.ready().await;
    let now = wait_under_way(&rig, |now| !now.runs.is_empty()).await;
    let expected = StepDownload {
        state: DownloadState::Loading,
        place: 0,
        received: 40,
        total: Some(100),
    };
    assert_eq!(now.runs[B].download(), Some(&expected));
    assert_eq!(now.ended, []);
}

#[tokio::test]
async fn a_run_that_ended_while_the_stream_was_away_is_read_again() {
    let rig = rig();
    rig.api
        .route(Method::Get, RUNTIMES, json!([loading(B, 40)]));
    let _l = rig.ready().await;
    wait_under_way(&rig, |now| !now.runs.is_empty()).await;

    rig.api.route(Method::Get, RUNTIMES, json!([installed(B)]));
    let stream = rig.api.wait_stream(RUNTIMES, 0).await;
    stream.send_json(json!({"reconnected": true}));
    let now = wait_under_way(&rig, |now| !now.ended.is_empty()).await;
    assert!(now.runs.is_empty());
    let ended: Vec<(&str, i64)> = now.ended.iter().map(told).collect();
    assert_eq!(ended, [(B, NOW)]);
}

fn told(ended: &EndedRun) -> (&str, i64) {
    (&ended.row, ended.ended_at)
}

#[tokio::test(start_paused = true)]
async fn an_answer_that_did_not_come_is_asked_for_again() {
    let rig = rig();
    rig.api.route_error(Method::Get, RUNTIMES, 500, "disk");
    let _l = rig.ready().await;
    rig.api.wait_call(Method::Get, RUNTIMES).await;
    rig.api.route(Method::Get, RUNTIMES, json!([loading(B, 1)]));
    wait_under_way(&rig, |now| now.runs.contains_key(B)).await;
}

use super::*;
use crate::core_api::ApiError;

const RUNTIMES: &str = "/v0/runtime";
const OUTPUT: &str = "/v0/runtime/b%40v1/output";
const B: &str = "b@v1";

fn failed(run: &str) -> serde_json::Value {
    json!({"namespace": B, "state": "absent", "last_return": {
        "execution_id": run, "method": "_install", "outcome": "failed", "variables": {},
        "steps": [{
            "index": 0, "title": "", "status": "failed", "type": "run", "error": "exit status 1"
        }]
    }})
}

fn reason(rig: &Rig) -> Option<String> {
    rig.downloads.read(LOCAL_CONNECTION_ID, |all| {
        let last = all.under_way.return_of(B)?;
        let is_read = !all.printed.is_to_read(last);
        is_read.then(|| all.printed.reason_of(last)).flatten()
    })
}

async fn wait_reason(
    rig: &Rig,
    wanted: &str,
) {
    let mut changes = rig.downloads.store().subscribe();
    while reason(rig).as_deref() != Some(wanted) {
        changes.changed().await.unwrap();
    }
}

fn prints(
    rig: &Rig,
    text: &str,
) {
    rig.api.route(Method::Get, OUTPUT, json!({ "text": text }));
}

#[tokio::test]
async fn what_a_program_printed_last_is_read_once_for_each_run_that_failed() {
    let rig = rig();
    rig.api.route(Method::Get, RUNTIMES, json!([failed("1")]));
    prints(&rig, "Unpacking\nNo space left\n");
    let _l = rig.ready().await;
    wait_reason(&rig, "No space left").await;

    prints(&rig, "No memory left\n");
    let runtimes = rig.api.wait_stream(RUNTIMES, 0).await;
    runtimes.send_json(failed("1"));
    runtimes.send_json(failed("2"));
    wait_reason(&rig, "No memory left").await;
    let paths = rig.api.calls().into_iter().map(|call| call.path);
    let asked: Vec<String> = paths.filter(|path| path.starts_with(OUTPUT)).collect();
    assert_eq!(asked, vec![format!("{OUTPUT}?method=install"); 2]);
}

#[tokio::test]
async fn a_program_without_output_leaves_the_error_of_its_step() {
    let rig = rig();
    rig.api.route(Method::Get, RUNTIMES, json!([failed("1")]));
    rig.api
        .route_error(Method::Get, OUTPUT, 404, "method has no output");
    let _l = rig.ready().await;
    wait_reason(&rig, "exit status 1").await;
}

#[tokio::test]
async fn an_answer_that_did_not_come_is_asked_for_again_on_a_new_connection() {
    let rig = rig();
    rig.api.route(Method::Get, RUNTIMES, json!([failed("1")]));
    rig.api.route_fn(Method::Get, OUTPUT, |_| async {
        Err(ApiError::transport("connection reset"))
    });
    let _l = rig.ready().await;
    rig.api.wait_call(Method::Get, OUTPUT).await;
    assert_eq!(reason(&rig), None);
    prints(&rig, "No space left\n");
    let arrow = rig.api.wait_stream("/v0/arrow", 0).await;
    arrow.send_json(json!({"reconnected": true}));
    wait_reason(&rig, "No space left").await;
}

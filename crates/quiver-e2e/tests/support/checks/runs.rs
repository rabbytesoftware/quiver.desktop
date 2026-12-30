use serde_json::Value;

use crate::support::daemon::Daemon;
use crate::support::events::wait::LONG;

const DOWNLOAD: &str = "download";

fn is_of(
    row: &Value,
    namespace: &str,
) -> bool {
    let named = row["namespace"].as_str().unwrap_or_default();
    named == namespace || named.starts_with(&format!("{namespace}@"))
}

pub async fn run_of(
    core: &Daemon,
    namespace: &str,
) -> Value {
    let reply = core.get("/v0/runtime").await.expect("read what goes on");
    assert_eq!(reply.status, 200, "{}", reply.body);
    let rows = reply.json();
    let mut rows = rows.as_array().expect("the rows").iter();
    rows.find(|row| is_of(row, namespace))
        .cloned()
        .unwrap_or_default()
}

fn download_in(row: &Value) -> Value {
    let mut steps = row["active_run"]["steps"].as_array().into_iter().flatten();
    let step = steps.find(|step| !step[DOWNLOAD].is_null());
    step.map(|step| step[DOWNLOAD].clone()).unwrap_or_default()
}

pub async fn wait_download(
    core: &Daemon,
    namespace: &str,
    state: &str,
) -> Value {
    let what = format!("the download of {namespace} to be {state}");
    core.until(&what, LONG, || async {
        let download = download_in(&run_of(core, namespace).await);
        (download["state"] == state).then_some(download)
    })
    .await
}

pub async fn wait_ended(
    core: &Daemon,
    namespace: &str,
    method: &str,
) -> Value {
    let what = format!("{method} of {namespace} to end");
    core.until(&what, LONG, || async {
        let row = run_of(core, namespace).await;
        let has_ended = row["active_run"].is_null() && row["last_return"]["method"] == method;
        has_ended.then(|| row["last_return"].clone())
    })
    .await
}

pub fn error_of(last: &Value) -> String {
    let mut steps = last["steps"].as_array().into_iter().flatten();
    let failed = steps.find(|step| step["status"] == "failed");
    let failed = failed.unwrap_or_else(|| panic!("no step failed: {last}"));
    failed["error"].as_str().unwrap_or_default().to_owned()
}

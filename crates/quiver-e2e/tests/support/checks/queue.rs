use serde_json::Value;

use crate::support::daemon::Daemon;
use crate::support::events::wait::LONG;

const UP_TO_THE_GATE: u64 = 2_000_000;

pub async fn jobs(core: &Daemon) -> Vec<Value> {
    let reply = core.get("/v0/download").await.expect("read the queue");
    assert_eq!(reply.status, 200, "this Core has no queue: {}", reply.body);
    let queue = reply.json();
    queue["jobs"].as_array().expect("jobs").clone()
}

fn is_of(
    job: &Value,
    namespace: &str,
) -> bool {
    let named = job["namespace"].as_str().unwrap_or_default();
    named == namespace || named.starts_with(&format!("{namespace}@"))
}

pub async fn wait_job(
    core: &Daemon,
    namespace: &str,
    what: &str,
    holds: impl Fn(&Value) -> bool,
) -> Value {
    let what = format!("the job of {namespace} to be {what}");
    core.until(&what, LONG, || async {
        let jobs = jobs(core).await;
        let mut own = jobs.into_iter().filter(|job| is_of(job, namespace));
        own.find(|job| holds(job))
    })
    .await
}

pub async fn wait_held(
    core: &Daemon,
    namespace: &str,
) -> u64 {
    let job = wait_job(core, namespace, "held at its gate", |job| {
        job["stage"] == "downloading" && job["received"].as_u64() >= Some(UP_TO_THE_GATE)
    })
    .await;
    job["received"].as_u64().unwrap_or_default()
}

pub async fn wait_done(
    core: &Daemon,
    namespace: &str,
) {
    let ended = wait_job(core, namespace, "finished", |job| {
        !job["finished_at"].is_null()
    })
    .await;
    assert_eq!(ended["stage"], "done", "{ended}");
}

use serde_json::Value;

use crate::support::daemon::Daemon;
use crate::support::events::wait::LONG;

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

pub async fn received(
    core: &Daemon,
    namespace: &str,
) -> u64 {
    let jobs = jobs(core).await;
    let own = jobs.iter().find(|job| is_of(job, namespace));
    let job = own.unwrap_or_else(|| panic!("no job of {namespace}: {jobs:?}"));
    assert_eq!(job["stage"], "downloading", "{job}");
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

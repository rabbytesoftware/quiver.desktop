use serde::Deserialize;
use serde_json::{json, Value};

use super::daemon::{enc, Daemon};
use super::events::wait::LONG;

#[derive(Debug, Clone, Deserialize, Default)]
pub struct ArrowDetail {
    pub namespace: String,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub user_installed: bool,
    pub selector_kind: Option<String>,
    pub resolved_ref: Option<String>,
    pub available: Option<Ref>,
    pub active_run: Option<ActiveRun>,
}

impl ArrowDetail {
    pub fn pid(&self) -> Option<u32> {
        self.active_run.as_ref().and_then(|run| run.pid)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Ref {
    #[serde(rename = "ref")]
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ActiveRun {
    pub pid: Option<u32>,
}

pub async fn arrow(
    d: &Daemon,
    ns: &str,
) -> (u16, Option<ArrowDetail>) {
    match d.get(&format!("/v0/arrow/{}", enc(ns))).await {
        Ok(r) => (r.status, r.data()),
        Err(_) => (0, None),
    }
}

pub async fn wait_arrow(
    d: &Daemon,
    ns: &str,
    what: &str,
    ok: impl Fn(&ArrowDetail) -> bool,
) -> ArrowDetail {
    d.until(&format!("{ns}: {what}"), LONG, || async {
        arrow(d, ns).await.1.filter(|a| ok(a))
    })
    .await
}

pub async fn channels(
    d: &Daemon,
    ns: &str,
) -> Vec<String> {
    let reply = d
        .get(&format!("/v0/arrow/{}/channels", enc(ns)))
        .await
        .expect("channels");
    assert_eq!(reply.status, 200, "channels of {ns}: {}", reply.body);
    reply.json()["channels"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|c| c["name"].as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

pub async fn library(d: &Daemon) -> Vec<(String, Vec<String>)> {
    let reply = d
        .get("/v0/arrow?user_installed=true")
        .await
        .expect("library");
    let items: Vec<Value> = reply.data().unwrap_or_default();
    items
        .iter()
        .map(|i| {
            let versions = i["versions"].as_array().cloned().unwrap_or_default();
            (
                i["namespace"].as_str().unwrap_or_default().to_string(),
                versions
                    .iter()
                    .filter_map(|v| v["ref"].as_str().map(String::from))
                    .collect(),
            )
        })
        .collect()
}

pub async fn check_now(
    d: &Daemon,
    ns: &str,
) -> u16 {
    let path = format!("/v0/arrow/{}", enc(ns));
    let reply = d.patch(&path, json!({})).await;
    reply.expect("check now").status
}

pub async fn add(
    d: &Daemon,
    ns: &str,
) -> u16 {
    d.post(&format!("/v0/arrow/{}", enc(ns)), None)
        .await
        .expect("add arrow")
        .status
}

pub async fn runtime(
    d: &Daemon,
    ns: &str,
    verb: &str,
) -> u16 {
    d.post(&format!("/v0/runtime/{}/{verb}", enc(ns)), Some(json!({})))
        .await
        .expect("runtime call")
        .status
}

pub async fn has_a_queue(d: &Daemon) -> bool {
    let reply = d.get("/v0/download").await.expect("ask for the queue");
    reply.status == 200
}

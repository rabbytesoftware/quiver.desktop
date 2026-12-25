mod active_run;
mod arrow_detail;
mod available_ref;

use serde_json::{json, Value};

use super::daemon::{enc, Daemon};
use super::events::wait::LONG;

pub use arrow_detail::ArrowDetail;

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
    let answered = format!("library: {} {}", reply.status, reply.body);
    let items: Option<Vec<Value>> = reply.data();
    let items = items.unwrap_or_else(|| panic!("{answered}"));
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

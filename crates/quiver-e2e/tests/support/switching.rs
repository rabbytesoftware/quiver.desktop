use std::path::Path;

use serde_json::json;
use tokio::process::{Child, Command};

use super::app::App;
use super::checks::queue::wait_job;
use super::daemon::{enc, Daemon};
use super::upstream::Gate;

const LONGER_THAN_THE_RUN: &str = "3000";

pub async fn open_during_the_switch(
    core: &Daemon,
    identity: &str,
    folder: &Path,
    program: &Path,
) -> Child {
    let gate = Gate::at(folder.join("update.gate"));
    let path = format!("/v0/arrow/{}/switch", enc(identity));
    let asked = core.post(&path, Some(json!({"selector": "beta"}))).await;
    let asked = asked.expect("ask for the switch");
    assert_eq!(asked.status, 202, "{}", asked.body);
    gate.reached().await;
    let opened = Command::new(program)
        .arg(LONGER_THAN_THE_RUN)
        .kill_on_drop(true)
        .spawn()
        .expect("open the app outside Quiver");
    drop(gate.open());
    opened
}

pub async fn wait_until_it_waits(
    core: &Daemon,
    arrow: &str,
    identity: &str,
) {
    let waiting = wait_job(core, arrow, "waiting for the app", |job| {
        job["waiting_for"] == identity
    });
    assert_eq!(waiting.await["stage"], "installing");
}

pub async fn wait_told(
    app: &mut App,
    arrow: &str,
    name: &str,
) {
    let told = format!("Waiting for {name} to close");
    app.click("sidebar.mode.downloads").await;
    app.matching(json!({"id": "downloads.progress", "label_contains": told}))
        .await;
    app.click(&format!("sidebar.row.{arrow}")).await;
    app.matching(json!({"id": "arrow.progress", "label_contains": told}))
        .await;
}

pub async fn wait_switched(
    core: &Daemon,
    arrow: &str,
) {
    wait_job(core, arrow, "switched", |job| {
        job["verb"] == "switch" && job["stage"] == "done"
    })
    .await;
}

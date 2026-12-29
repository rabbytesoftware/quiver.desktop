use std::path::Path;

use serde_json::json;
use tokio::process::Command;

use crate::support::arrows::wait_arrow;
use crate::support::daemon::enc;
use crate::support::family::Family;
use crate::support::upstream::Upstream;

const REPO: &str = "rabbytesoftware/e2e-replaced";
const REPLACED: &str = "github.com/rabbytesoftware/e2e-replaced";
const APP: &str = "app";
const LONGER_THAN_THE_RUN: &str = "3000";
const PROGRAM: &str = "e2e-replaced";
const OLDER: &str = "stable-1.0\n";
const NEWER: &str = "beta-1.0";
const SET_ASIDE: &str = ".quiver-old";

fn set_aside_in(folder: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(folder).expect("the folder of the arrow");
    let names = entries.map(|entry| entry.expect("a file").file_name());
    let names = names.map(|name| name.to_string_lossy().into_owned());
    names.filter(|name| name.contains(SET_ASIDE)).collect()
}

fn release_in(app: &Path) -> String {
    std::fs::read_to_string(app.join("release")).expect("the release of the app")
}

async fn switch(
    family: &Family,
    row: &str,
) {
    let path = format!("/v0/arrow/{}/switch", enc(row));
    let asked = family
        .core
        .post(&path, Some(json!({"selector": "beta"})))
        .await;
    let asked = asked.expect("ask for the switch");
    assert_eq!(asked.status, 202, "{}", asked.body);
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_app_that_is_open_runs_on_while_a_switch_replaces_it() {
    Upstream::load().publish_repo_tag(REPO, NEWER);
    let family = Family::launch("replaced_while_open").await;
    let older = family.install(REPLACED).await;
    let folders = family.home.quiver().join("namespaces");
    let place = folders.join(&older).join(APP);
    assert_eq!(release_in(&place), OLDER);
    let mut opened = Command::new(place.join(PROGRAM))
        .arg(LONGER_THAN_THE_RUN)
        .kill_on_drop(true)
        .spawn()
        .expect("open the app outside Quiver");

    switch(&family, &older).await;
    let newer = format!("{REPLACED}@beta");
    wait_arrow(&family.core, &newer, "switched", |arrow| {
        arrow.user_installed
            && arrow.state == "ready"
            && arrow.resolved_ref.as_deref() == Some(NEWER)
    })
    .await;
    let ended = opened.try_wait().expect("look at the open app");
    assert_eq!(ended, None, "the open app was ended");
    let folder = folders.join(&newer);
    assert_eq!(release_in(&folder.join(APP)).trim(), NEWER);
    let aside = set_aside_in(&folder);
    assert_eq!(aside, Vec::<String>::new(), "files are left");
    assert!(!folders.join(&older).exists(), "the old folder is left");
    opened.kill().await.expect("close the app");
}

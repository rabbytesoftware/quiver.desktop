use std::path::Path;

use tokio::process::Command;

use crate::support::arrows::{check_now, wait_arrow};
use crate::support::desktop::native_menu::opened;
use crate::support::desktop::version_menu::{choose_channel, IN_SETTINGS};
use crate::support::events::wait::{within, SHORT};
use crate::support::family::Family;
use crate::support::upstream::Upstream;

const REPO: &str = "rabbytesoftware/e2e-replaced";
const REPLACED: &str = "github.com/rabbytesoftware/e2e-replaced";
const OTHER: &str = "beta";
const FIRST_MENU: usize = 1;
const APP: &str = "app";
const LONGER_THAN_THE_RUN: &str = "3000";
const PROGRAM: &str = "e2e-replaced";
const OLDER: &str = "stable-1.0\n";
const UPDATE: &str = "stable-1.1";
const OK: u16 = 200;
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

async fn switch_in_settings(family: &mut Family) {
    let app = &mut family.app;
    app.click("arrow.open-settings").await;
    app.click("arrow.settings.version").await;
    app.click(IN_SETTINGS).await;
    let offered = opened(app, FIRST_MENU).await;
    choose_channel(app, IN_SETTINGS, &offered, OTHER, FIRST_MENU).await;
    app.click("arrow.settings.apply").await;
    app.gone("arrow.settings").await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_app_that_is_open_runs_on_while_a_switch_replaces_it() {
    Upstream::load().publish_repo_tag(REPO, NEWER);
    let mut family = Family::launch("replaced_while_open").await;
    let older = family.install(REPLACED).await;
    let folders = family.home.quiver().join("namespaces");
    let place = folders.join(&older).join(APP);
    assert_eq!(release_in(&place), OLDER);
    let mut open = Command::new(place.join(PROGRAM))
        .arg(LONGER_THAN_THE_RUN)
        .kill_on_drop(true)
        .spawn()
        .expect("open the app outside Quiver");
    family.app.click(&format!("sidebar.row.{REPLACED}")).await;
    family.app.node("arrow.action.stop").await;
    Upstream::load().publish_repo_tag(REPO, UPDATE);
    assert_eq!(check_now(&family.core, &older).await, OK);
    family.app.node("arrow.action.update").await;
    family.app.node("arrow.action.stop").await;
    family.app.shot("opened-by-hand").await;

    switch_in_settings(&mut family).await;
    let newer = format!("{REPLACED}@{OTHER}");
    wait_arrow(&family.core, &newer, "switched", |arrow| {
        arrow.user_installed
            && arrow.state == "running"
            && arrow.resolved_ref.as_deref() == Some(NEWER)
    })
    .await;
    let ended = open.try_wait().expect("look at the open app");
    assert_eq!(ended, None, "the open app was ended");
    let folder = folders.join(&newer);
    assert_eq!(release_in(&folder.join(APP)).trim(), NEWER);
    let aside = set_aside_in(&folder);
    assert_eq!(aside, Vec::<String>::new(), "files are left");
    assert!(!folders.join(&older).exists(), "the old folder is left");

    family.app.click("arrow.action.stop").await;
    let end = within("the app to end", SHORT, open.wait()).await;
    end.expect("the end of the app");
    family.app.node("arrow.action.start").await;
}

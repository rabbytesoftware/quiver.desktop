use std::path::Path;

use crate::support::family::Family;
use crate::support::switching::{
    open_during_the_switch, wait_switched, wait_told, wait_until_it_waits,
};
use crate::support::upstream::Upstream;

const REPO: &str = "rabbytesoftware/e2e-replaced";
const REPLACED: &str = "github.com/rabbytesoftware/e2e-replaced";
const NAME: &str = "E2E Replaced";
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

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_open_app_keeps_its_files_while_the_switch_that_replaced_them_waits() {
    Upstream::load().publish_repo_tag(REPO, NEWER);
    let mut family = Family::launch("replaced_while_open").await;
    let older = family.install(REPLACED).await;
    let folder = family.home.quiver().join("namespaces").join(&older);
    let place = folder.join("app");
    let program = place.join(PROGRAM);
    assert_eq!(release_in(&place), OLDER);

    let mut opened = open_during_the_switch(&family.core, &older, &folder, &program).await;
    wait_until_it_waits(&family.core, REPLACED, &older).await;
    wait_told(&mut family.app, REPLACED, NAME).await;
    family.app.shot("waiting").await;
    assert_eq!(release_in(&place).trim(), NEWER);
    let aside = set_aside_in(&folder);
    assert_eq!(aside.len(), 1, "{aside:?}");
    assert_eq!(release_in(&folder.join(&aside[0])), OLDER);
    let ended = opened.try_wait().expect("look at the open app");
    assert_eq!(ended, None, "the open app was ended");

    opened.kill().await.expect("close the app");
    wait_switched(&family.core, REPLACED).await;
    family.app.gone("arrow.progress").await;
    assert!(family.is_installed(&format!("{REPLACED}@beta")).await);
    assert_eq!(release_in(&place).trim(), NEWER);
    assert_eq!(
        set_aside_in(&folder),
        Vec::<String>::new(),
        "files are left"
    );
    family.app.shot("switched").await;
}

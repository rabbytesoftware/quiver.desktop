use std::path::PathBuf;

use crate::support::arrows::{check_now, wait_arrow};
use crate::support::checks::placed_app::PlacedApp;
use crate::support::env::required;
use crate::support::family::Family;
use crate::support::upstream::Upstream;

const APP_REPO: &str = "rabbytesoftware/e2e-app";
const APP: &str = "github.com/rabbytesoftware/e2e-app";
const OLDER: &str = "stable-1.0";
const NEWER: &str = "beta-1.0";
const NEEDS_REPO: &str = "rabbytesoftware/e2e-needs-app";
const NEEDS: &str = "github.com/rabbytesoftware/e2e-needs-app";
const NEEDS_NAME: &str = "E2E Needs App";
const NEEDS_NEWER: &str = "stable-1.1";
const OK: u16 = 200;

async fn update_what_needs_it(
    family: &mut Family,
    needs: &str,
) {
    let arrows = PathBuf::from(required("QUIVER_E2E_ARROWS"));
    let manifest = arrows.join("e2e-needs-app/ARROW.next.md");
    Upstream::load().publish_manifest(NEEDS_REPO, NEEDS_NEWER, &manifest);
    assert_eq!(check_now(&family.core, needs).await, OK);

    family.app.click(&format!("sidebar.row.{NEEDS}")).await;
    family.wait_page(NEEDS_NAME).await;
    family.app.click("arrow.action.update").await;
    wait_arrow(&family.core, needs, "updated", |arrow| {
        arrow.state == "ready" && arrow.resolved_ref.as_deref() == Some(NEEDS_NEWER)
    })
    .await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_app_set_aside_for_a_newer_one_opens_again_once_that_is_gone() {
    Upstream::load().publish_repo_tag(APP_REPO, NEWER);
    let mut family = Family::launch("set_aside").await;
    let older = family.install(APP).await;
    let needs = family.install(NEEDS).await;
    let newer = format!("{APP}@beta");
    let namespaces = family.home.quiver().join("namespaces");
    let placed = PlacedApp::of(&family.home);
    placed.wait_in(&namespaces.join(&older)).await;
    placed.assert_opens(OLDER).await;

    update_what_needs_it(&mut family, &needs).await;
    assert!(family.is_installed(&newer).await, "it wasn't brought along");
    assert!(family.is_installed(&older).await, "a person asked for it");
    placed.wait_in(&namespaces.join(&newer)).await;
    placed.assert_opens(NEWER).await;

    family.app.click("arrow.open-settings").await;
    family.app.click("arrow.settings.uninstall").await;
    family.wait_gone(&needs).await;
    family.wait_gone(&newer).await;
    placed.wait_in(&namespaces.join(&older)).await;
    placed.assert_opens(OLDER).await;
    assert!(family.is_installed(&older).await, "it went as well");
    family.app.shot("the-older-one-is-back").await;
}

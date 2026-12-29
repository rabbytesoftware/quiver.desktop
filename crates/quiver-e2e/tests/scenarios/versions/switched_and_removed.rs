use crate::support::arrows::wait_arrow;
use crate::support::checks::placed_app::PlacedApp;
use crate::support::checks::printed::until_printed;
use crate::support::desktop::native_alert::agree;
use crate::support::desktop::native_menu::opened;
use crate::support::desktop::version_menu::{choose_channel, IN_SETTINGS};
use crate::support::events::process_end::end_of;
use crate::support::events::wait::{within, SHORT};
use crate::support::family::Family;
use crate::support::leftovers::arrows_running_in;
use crate::support::lifecycle::start_from_page;
use crate::support::upstream::Upstream;

const REPO: &str = "rabbytesoftware/e2e-app";
const APP: &str = "github.com/rabbytesoftware/e2e-app";
const APP_NAME: &str = "E2E App";
const FIRST_RELEASE: &str = "stable-1.0";
const OTHER: &str = "beta";
const OTHER_RELEASE: &str = "beta-1.0";
const FIRST_MENU: usize = 1;

async fn switch_in_settings(family: &mut Family) -> String {
    family.app.click(&format!("sidebar.row.{APP}")).await;
    family.wait_page(APP_NAME).await;
    family.app.click("arrow.open-settings").await;
    family.app.click("arrow.settings.version").await;
    family.app.click(IN_SETTINGS).await;
    let offered = opened(&mut family.app, FIRST_MENU).await;
    choose_channel(&mut family.app, IN_SETTINGS, &offered, OTHER, FIRST_MENU).await;
    family.app.click("arrow.settings.apply").await;
    family.app.gone("arrow.settings").await;
    let switched = format!("{APP}@{OTHER}");
    wait_arrow(&family.core, &switched, "installed", |arrow| {
        arrow.user_installed
            && arrow.state == "ready"
            && arrow.resolved_ref.as_deref() == Some(OTHER_RELEASE)
    })
    .await;
    switched
}

async fn run_and_stop(
    family: &mut Family,
    identity: &str,
) {
    start_from_page(&mut family.app, APP).await;
    let running = wait_arrow(&family.core, identity, "running", |arrow| {
        arrow.pid().is_some()
    });
    let pid = running.await.pid().expect("its process");
    until_printed(&family.core, identity, OTHER_RELEASE).await;
    let running = arrows_running_in(&family.home.root);
    assert!(running.contains(&pid), "{pid} isn't in {running:?}");
    family.app.shot("runs-switched").await;
    family.app.click("arrow.action.stop").await;
    within("the app to end", SHORT, end_of(pid)).await;
    family.app.node("arrow.action.start").await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn a_switched_app_runs_and_leaves_nothing_once_it_is_removed() {
    Upstream::load().publish_repo_tag(REPO, OTHER_RELEASE);
    let mut family = Family::launch("switched_and_removed").await;
    let first = family.install(APP).await;
    let folders = family.home.quiver().join("namespaces");
    let placed = PlacedApp::of(&family.home);
    placed.wait_in(&folders.join(&first)).await;
    placed.assert_opens(FIRST_RELEASE).await;

    let switched = switch_in_settings(&mut family).await;
    placed.wait_in(&folders.join(&switched)).await;
    placed.assert_opens(OTHER_RELEASE).await;
    run_and_stop(&mut family, &switched).await;

    family.app.click("arrow.open-settings").await;
    family.app.click("arrow.settings.uninstall").await;
    family.wait_gone(&switched).await;
    family.app.node("arrow.action.install").await;
    placed.wait_gone().await;

    family.app.click("arrow.open-settings").await;
    family.app.click("arrow.settings.remove").await;
    agree(&mut family.app).await;
    family.wait_left(APP).await;
    family.app.gone(&format!("sidebar.row.{APP}")).await;
    family.app.shot("removed").await;
    placed.wait_no_folder().await;
    let left = arrows_running_in(&family.home.root);
    assert_eq!(left, Vec::<u32>::new(), "processes are left");
}

use crate::support::arrows::wait_arrow;
use crate::support::family::{Family, MAP, PARENT, THEME};
use crate::support::lifecycle::execute;

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn a_parent_runs_on_when_an_extension_is_uninstalled() {
    let mut family = Family::launch("extension_uninstalled").await;
    let parent = family.install(PARENT).await;
    let (theme, map) = (family.install(THEME).await, family.install(MAP).await);
    execute(&family.core, &parent).await;
    let running = wait_arrow(&family.core, &parent, "running", |arrow| {
        arrow.pid().is_some()
    });
    let pid = running.await.pid();

    family.open_parent().await;
    family.app.click("arrow.open-settings").await;
    family.app.click("arrow.settings.extensions").await;
    let uninstall = format!("arrow.settings.uninstall.{theme}");
    family.app.click(&uninstall).await;
    family.wait_gone(&theme).await;
    family.app.gone(&uninstall).await;
    assert!(
        !family.is_kept(&parent, "plain-theme"),
        "it was left behind"
    );
    assert!(family.is_kept(&parent, "small-map"), "the other went too");
    assert!(family.is_installed(&map).await, "the other went too");

    let after = wait_arrow(&family.core, &parent, "running still", |arrow| {
        arrow.state == "running"
    });
    assert_eq!(after.await.pid(), pid, "it was started again");
    family.app.node("arrow.action.stop").await;
    family.app.shot("runs-on").await;
}

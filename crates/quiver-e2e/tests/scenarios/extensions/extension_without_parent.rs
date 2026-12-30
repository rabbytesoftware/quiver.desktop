use crate::support::arrows::wait_arrow;
use crate::support::family::{Family, PARENT, THEME, THEME_NAME};
use crate::support::lifecycle::register;

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_extension_leads_to_its_parent_when_that_is_not_installed() {
    let mut family = Family::launch("extension_without_parent").await;
    let theme = register(&family.core, THEME).await;
    family.find_by_address(THEME, THEME_NAME).await;
    family.app.click("arrow.action.install").await;
    family.wait_parent_page().await;
    assert!(!family.is_installed(&theme).await, "it stands alone");
    family.app.shot("led-to-the-parent").await;

    let parent = format!("{PARENT}@stable");
    family.app.click("arrow.action.install").await;
    wait_arrow(&family.core, &parent, "installed", |arrow| {
        arrow.state == "ready"
    })
    .await;
    family
        .app
        .click(&format!("arrow.extensions.tile.{THEME}"))
        .await;
    family.wait_page(THEME_NAME).await;
    family.app.click("arrow.action.install").await;
    wait_arrow(&family.core, &theme, "installed", |arrow| {
        arrow.state == "ready"
    })
    .await;
    assert!(
        family.is_kept(&parent, "plain-theme"),
        "its step didn't run"
    );
}

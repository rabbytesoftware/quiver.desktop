use serde_json::{json, Value};

use crate::support::arrows::arrow;
use crate::support::daemon::enc;
use crate::support::desktop::native_alert::agree;
use crate::support::family::{Family, PARENT, THEME, THEME_NAME};
use crate::support::lifecycle::register;

const REMOVE: &str = "arrow.settings.remove";
const REFUSED: u16 = 422;

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn a_parent_leaves_the_library_alone_when_its_extension_was_never_installed() {
    let mut family = Family::launch("parent_removed").await;
    register(&family.core, PARENT).await;
    let theme = register(&family.core, THEME).await;
    family.open_parent().await;
    family.app.click("arrow.open-settings").await;
    family.app.click(REMOVE).await;
    agree(&mut family.app).await;
    family.wait_left(PARENT).await;
    family.app.gone(&format!("sidebar.row.{PARENT}")).await;
    family.app.node(&format!("sidebar.row.{THEME}")).await;
    family.app.shot("it-stays").await;
    let (_, row) = arrow(&family.core, &theme).await;
    assert!(row.is_some_and(|row| row.user_installed), "it left as well");
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_installed_parent_leaves_only_after_its_uninstall_and_names_what_goes_along() {
    let mut family = Family::launch("parent_removed_installed").await;
    let parent = family.install(PARENT).await;
    let theme = family.install(THEME).await;
    family.open_parent().await;
    family.app.click("arrow.open-settings").await;
    family.app.node("arrow.settings.uninstall").await;
    assert_eq!(family.app.find(REMOVE).await, None, "it is offered");
    let path = format!("/v0/arrow/{}", enc(&parent));
    let refused = family.core.delete(&path).await.expect("ask Core");
    assert_eq!(refused.status, REFUSED, "{}", refused.body);
    let answer: Value = serde_json::from_str(&refused.body).expect("an answer");
    assert_eq!(answer["code"], "arrow_installed", "{answer}");

    family.app.click("arrow.settings.uninstall").await;
    family.app.click("removal.confirm").await;
    for identity in [&theme, &parent] {
        family.wait_gone(identity).await;
    }
    family.app.node("arrow.action.install").await;

    family.app.click("arrow.open-settings").await;
    family.app.click(REMOVE).await;
    let told = format!("{THEME_NAME} will be removed with it.");
    let told = json!({"id": "removal.extensions", "label_contains": told});
    family.app.matching(told).await;
    family.app.shot("asked").await;
    family.app.click("removal.confirm").await;
    for arrow in [PARENT, THEME] {
        family.wait_left(arrow).await;
        family.app.gone(&format!("sidebar.row.{arrow}")).await;
    }
}

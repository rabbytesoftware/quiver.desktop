use serde_json::{json, Value};

use crate::support::arrows::library;
use crate::support::daemon::{enc, Daemon};
use crate::support::desktop::native_alert::agree;
use crate::support::events::wait::LONG;
use crate::support::family::{Family, MAP, MAP_NAME, PARENT, THEME, THEME_NAME};
use crate::support::lifecycle::register;

const REMOVE: &str = "arrow.settings.remove";
const REFUSED: u16 = 422;

async fn versions_of(
    core: &Daemon,
    arrow: &str,
) -> usize {
    let library = library(core).await;
    let rows = library.iter().filter(|(row, _)| row == arrow);
    rows.map(|(_, versions)| versions.len()).sum()
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn the_last_version_of_a_parent_names_every_extension_and_takes_them_along() {
    let mut family = Family::launch("parent_removed").await;
    let parent = family.install(PARENT).await;
    let theme = family.install(THEME).await;
    register(&family.core, MAP).await;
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
    for name in [THEME_NAME, MAP_NAME] {
        let told = json!({"id": "removal.extensions", "label_contains": name});
        family.app.matching(told).await;
    }
    family.app.shot("asked").await;
    family.app.click("removal.confirm").await;
    for arrow in [PARENT, THEME, MAP] {
        family.wait_left(arrow).await;
        family.app.gone(&format!("sidebar.row.{arrow}")).await;
    }
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn one_of_two_versions_of_a_parent_leaves_alone() {
    let mut family = Family::launch("parent_version_removed").await;
    register(&family.core, PARENT).await;
    register(&family.core, &format!("{PARENT}@develop")).await;
    register(&family.core, THEME).await;
    assert_eq!(versions_of(&family.core, PARENT).await, 2);
    family.open_parent().await;
    family.app.click("arrow.open-settings").await;
    family.app.click(REMOVE).await;
    agree(&mut family.app).await;
    let one_left = || async { (versions_of(&family.core, PARENT).await == 1).then_some(()) };
    family
        .core
        .until("one version to leave", LONG, one_left)
        .await;
    assert_eq!(versions_of(&family.core, THEME).await, 1, "it left as well");
    family.app.node(&format!("sidebar.row.{PARENT}")).await;
    family.app.node(&format!("sidebar.row.{THEME}")).await;
    family.app.shot("the-other-stays").await;
}

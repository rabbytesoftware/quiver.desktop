use serde_json::{json, Value};

use crate::support::arrows::library;
use crate::support::daemon::{enc, Daemon};
use crate::support::desktop::native_alert::agree;
use crate::support::events::wait::LONG;
use crate::support::family::{Family, MAP, MAP_NAME, PARENT, THEME, THEME_NAME};
use crate::support::lifecycle::register;

const REMOVE: &str = "arrow.settings.remove";
const USUAL: &str = "stable";
const OTHER: &str = "develop";
const REFUSED: u16 = 422;

async fn versions_of(
    core: &Daemon,
    arrow: &str,
) -> Vec<String> {
    let library = library(core).await.into_iter();
    let rows = library.filter(|(row, _)| row == arrow);
    rows.flat_map(|(_, versions)| versions).collect()
}

async fn add_another_version(family: &mut Family) {
    register(&family.core, &format!("{PARENT}@{OTHER}")).await;
    let known = |state: &Value| !state["arrowStates"][format!("{PARENT}@{OTHER}")].is_null();
    let what = "Quiver to know both versions";
    family.app.until_state(what, known).await;
}

async fn wait_only_the_other(family: &mut Family) {
    let left = || async { (versions_of(&family.core, PARENT).await == [OTHER]).then_some(()) };
    family.core.until("one version to leave", LONG, left).await;
    let gone = |state: &Value| state["arrowStates"][format!("{PARENT}@{USUAL}")].is_null();
    family.app.until_state("Quiver to know it", gone).await;
    family.app.shot("the-other-stays").await;
    assert_eq!(versions_of(&family.core, THEME).await, [USUAL]);
    family.app.node(&format!("sidebar.row.{PARENT}")).await;
    family.app.node(&format!("sidebar.row.{THEME}")).await;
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
    assert_eq!(answer["code"], "dependents_exist", "{answer}");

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
    register(&family.core, THEME).await;
    family.open_parent().await;
    add_another_version(&mut family).await;
    family.app.click("arrow.open-settings").await;
    family.app.click(REMOVE).await;
    agree(&mut family.app).await;
    wait_only_the_other(&mut family).await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_extension_of_the_version_that_leaves_stays_while_another_version_does() {
    let mut family = Family::launch("parent_linked_version_removed").await;
    let parent = family.install(PARENT).await;
    let theme = family.install(THEME).await;
    family.open_parent().await;
    add_another_version(&mut family).await;
    family.app.click("arrow.open-settings").await;
    family.app.click("arrow.settings.uninstall").await;
    family.app.click("removal.confirm").await;
    for identity in [&theme, &parent] {
        family.wait_gone(identity).await;
    }
    family.app.node("arrow.action.install").await;

    family.app.click("arrow.open-settings").await;
    family.app.click(REMOVE).await;
    agree(&mut family.app).await;
    wait_only_the_other(&mut family).await;
}

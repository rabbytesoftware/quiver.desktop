use serde_json::{json, Value};

use crate::support::arrows::{runtime, wait_arrow};
use crate::support::family::{Family, PARENT, THEME, THEME_NAME};
use crate::support::lifecycle::register;

const REFUSED: std::ops::Range<u16> = 400..500;

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_extension_is_installed_from_its_page_and_never_started_by_itself() {
    let mut family = Family::launch("extension_installed").await;
    let parent = family.install(PARENT).await;
    let theme = register(&family.core, THEME).await;
    family.find_by_address(THEME, THEME_NAME).await;
    let chip = json!({"id": "arrow.parent", "label_contains": "Extension for E2E Parent"});
    family.app.matching(chip).await;
    family.app.click("arrow.action.install").await;
    wait_arrow(&family.core, &theme, "installed", |arrow| {
        arrow.state == "ready"
    })
    .await;
    assert!(
        family.is_kept(&parent, "plain-theme"),
        "its step didn't run"
    );

    family.app.gone("arrow.progress").await;
    family.app.gone("arrow.action.install").await;
    let what = "Quiver to know that it is installed";
    let is_ready = |state: &Value| state["arrowStates"][&theme] == "ready";
    family.app.until_state(what, is_ready).await;
    family.app.shot("installed").await;
    let start = family.app.find("arrow.action.start").await;
    assert_eq!(start, None, "it can be started");
    let status = runtime(&family.core, &theme, "execute").await;
    assert!(REFUSED.contains(&status), "Core answered {status}");
    family.app.click("arrow.parent").await;
    family.wait_parent_page().await;
}

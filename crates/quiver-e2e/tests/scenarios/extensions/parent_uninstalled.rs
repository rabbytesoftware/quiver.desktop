use serde_json::json;

use crate::support::app::App;
use crate::support::family::{Family, MAP, MAP_NAME, PARENT, THEME, THEME_NAME};

const UNINSTALL: &str = "arrow.settings.uninstall";

async fn ask(app: &mut App) {
    app.click(UNINSTALL).await;
    for name in [THEME_NAME, MAP_NAME] {
        let told = json!({"id": "removal.extensions", "label_contains": name});
        app.matching(told).await;
    }
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn uninstalling_a_parent_asks_about_its_extensions_and_does_what_is_answered() {
    let mut family = Family::launch("parent_uninstalled").await;
    let parent = family.install(PARENT).await;
    let extensions = [family.install(THEME).await, family.install(MAP).await];
    family.open_parent().await;
    family.app.click("arrow.open-settings").await;
    ask(&mut family.app).await;
    family.app.shot("asked").await;
    family.app.click("removal.cancel").await;
    family.app.gone("removal").await;

    ask(&mut family.app).await;
    for identity in [&parent, &extensions[0], &extensions[1]] {
        assert!(family.is_installed(identity).await, "{identity} is gone");
    }
    family.app.click("removal.confirm").await;
    for identity in [&extensions[0], &extensions[1], &parent] {
        family.wait_gone(identity).await;
    }
    family.app.gone("arrow.progress").await;
    family.app.node("arrow.action.install").await;
    family.app.shot("all-uninstalled").await;
}

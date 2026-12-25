use serde_json::json;

use crate::support::family::{Family, MAP, PARENT, THEME};

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn settings_show_every_extension_under_its_type() {
    let mut family = Family::launch("extension_in_settings").await;
    family.install(PARENT).await;
    let (theme, map) = (family.install(THEME).await, family.install(MAP).await);
    family.open_parent().await;
    let app = &mut family.app;
    for kind in ["theme", "map"] {
        app.node(&format!("arrow.extensions.kind.{kind}")).await;
    }
    app.click("arrow.open-settings").await;
    app.click("arrow.settings.extensions").await;
    for extension in [&theme, &map] {
        app.node(&format!("arrow.settings.uninstall.{extension}"))
            .await;
    }
    app.shot("in-settings").await;
    for plural in ["Themes", "Maps"] {
        app.matching(json!({"prefix": "arrow.settings.", "label_contains": plural}))
            .await;
    }
}

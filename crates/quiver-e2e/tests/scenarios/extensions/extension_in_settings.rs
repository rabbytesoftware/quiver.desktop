use crate::support::family::{Family, MAP, PARENT, THEME};

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn the_page_shows_extensions_by_their_type_and_settings_all_of_them() {
    let mut family = Family::launch("extension_in_settings").await;
    family.install(PARENT).await;
    let (theme, map) = (family.install(THEME).await, family.install(MAP).await);
    family.open_parent().await;
    let app = &mut family.app;
    for (kind, shown, other) in [("theme", THEME, MAP), ("map", MAP, THEME)] {
        app.click(&format!("arrow.extensions.kind.{kind}")).await;
        app.gone(&format!("arrow.extensions.tile.{other}")).await;
        app.node(&format!("arrow.extensions.tile.{shown}")).await;
    }
    app.click("arrow.open-settings").await;
    app.click("arrow.settings.extensions").await;
    for extension in [&theme, &map] {
        app.node(&format!("arrow.settings.uninstall.{extension}"))
            .await;
    }
    let section = app.node("arrow.settings.extensions").await;
    assert_eq!(section.label, "Extensions");
    app.shot("in-settings").await;
}

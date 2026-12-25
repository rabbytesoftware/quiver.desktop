use serde_json::json;

use crate::support::family::{Family, MAP, PARENT, THEME, THEME_NAME};
use crate::support::lifecycle::register;

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_extension_is_found_on_the_page_of_its_parent_and_in_the_search() {
    let mut family = Family::launch("extension_found").await;
    family.install(PARENT).await;
    register(&family.core, MAP).await;
    family.open_parent().await;
    let app = &mut family.app;
    let map = format!("arrow.extensions.tile.{MAP}");
    app.node(&map).await;
    app.type_into("arrow.extensions.search", "plain-theme")
        .await;
    let card =
        json!({"id": format!("arrow.extensions.tile.{THEME}"), "label_contains": THEME_NAME});
    app.matching(card).await;
    app.gone(&map).await;
    app.shot("on-the-page").await;

    app.enter_text("sidebar.search", "plain-theme").await;
    app.hover(&format!("search.tile.{THEME}")).await;
    let badge =
        json!({"id": format!("search.tile.{THEME}-parent"), "label_contains": "E2E Parent"});
    app.matching(badge).await;
    app.gone(&format!("search.tile.{MAP}")).await;
    app.shot("in-the-search").await;
    app.click(&format!("search.tile.{THEME}-parent")).await;
    family.wait_parent_page().await;
}

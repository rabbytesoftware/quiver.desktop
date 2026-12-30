use serde_json::json;

use crate::support::family::{Family, PARENT, THEME, THEME_NAME};

const ANOTHER: &str = "github.com/rabbytesoftware/e2e-live";

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_extension_stands_under_its_parent_and_leads_back_to_it() {
    let mut family = Family::launch("extension_in_library").await;
    family.install(PARENT).await;
    family.install(ANOTHER).await;
    family.install(THEME).await;
    let app = &mut family.app;
    let theme = app.node(&format!("sidebar.row.{THEME}")).await;
    let parent = app.node(&format!("sidebar.row.{PARENT}")).await;
    let other = app.node(&format!("sidebar.row.{ANOTHER}")).await;
    assert!(theme.y > parent.y, "{theme:?} isn't under {parent:?}");
    let is_between = parent.y < other.y && other.y < theme.y;
    assert!(!is_between, "{other:?} is between them");

    app.enter_text("sidebar.search", "plain theme").await;
    app.matching(json!({"id": format!("search.tile.{THEME}"), "label_contains": THEME_NAME}))
        .await;
    app.shot("found").await;
    app.click(&format!("search.tile.{THEME}")).await;
    family.wait_page(THEME_NAME).await;
    family.app.click("arrow.parent").await;
    family.wait_parent_page().await;

    family.app.click(&format!("sidebar.row.{THEME}")).await;
    family.wait_page(THEME_NAME).await;
    family.app.shot("its-own-page").await;
    family.app.click("arrow.back").await;
    family.wait_parent_page().await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn the_page_of_the_library_leaves_extensions_out_of_its_list_and_its_count() {
    let mut family = Family::launch("extension_not_listed").await;
    family.install(PARENT).await;
    family.install(THEME).await;
    let app = &mut family.app;
    app.node(&format!("sidebar.row.{THEME}")).await;
    app.click("sidebar.mode.library").await;
    app.node(&format!("library.tile.{PARENT}")).await;
    app.shot("library").await;
    let listed = app.with_prefix("library.tile.").await;
    let shows_it = listed.iter().any(|tile| tile.id.contains(THEME));
    assert!(!shows_it, "{listed:?}");
    let all = app.node("library.filter.all").await;
    assert_eq!(all.label, format!("All {}", listed.len()));
}

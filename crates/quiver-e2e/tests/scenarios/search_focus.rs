use serde_json::json;

use crate::support::app::App;
use crate::support::daemon::Daemon;
use crate::support::env::{required, Env};
use crate::support::home::Home;
use crate::support::lifecycle::register;

const SEARCH: &str = "sidebar.search";

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn the_search_field_changes_the_page_only_when_something_is_typed() {
    let env = Env::load("search_focus");
    let home = Home::fresh(&env, "search_focus");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    let arrow = required("QUIVER_E2E_UPDATABLE_NS");
    register(&core, &arrow).await;

    app.click("sidebar.settings").await;
    app.node("screen.settings").await;
    app.click(SEARCH).await;
    app.matching(json!({"id": SEARCH, "state_contains": "[focused]"}))
        .await;
    assert!(
        app.find("screen.settings").await.is_some(),
        "it left Settings"
    );
    assert!(
        app.find("screen.search").await.is_none(),
        "it shows results"
    );
    app.shot("focused").await;

    app.type_into(SEARCH, "redis").await;
    app.route("/search").await;
    app.node("screen.search").await;
    app.matching(json!({"id": SEARCH, "state_contains": "redis"}))
        .await;
    app.shot("typed").await;

    app.click(&format!("sidebar.row.{arrow}")).await;
    app.node("screen.arrow").await;
    let search = app.node(SEARCH).await;
    assert!(!search.state.contains("[focused]"), "{search:?}");
}

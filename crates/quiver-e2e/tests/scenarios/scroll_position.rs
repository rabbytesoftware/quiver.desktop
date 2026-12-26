use serde_json::json;

use crate::support::app::App;
use crate::support::daemon::Daemon;
use crate::support::env::{required, Env};
use crate::support::home::Home;
use crate::support::lifecycle::register;

const LOW: (u32, u32) = (1000, 520);
const DOWN: f32 = 300.0;
const CLEARLY: f32 = 20.0;
const ROUNDED: f32 = 2.0;
const TOP: &str = "arrow.hero.banner";

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn a_page_that_was_scrolled_opens_at_its_top_again() {
    let env = Env::load("scroll_position");
    let home = Home::fresh(&env, "scroll_position");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    let long = required("QUIVER_E2E_UPDATABLE_NS");
    register(&core, &long).await;
    app.resize(LOW).await;
    let row = format!("sidebar.row.{long}");
    app.click(&row).await;
    let at = app.node(TOP).await.y;
    app.bridge.scroll(TOP, 0.0, DOWN).await.expect("scroll");
    app.matching(json!({"id": TOP, "y_lt": at - CLEARLY})).await;
    app.shot("scrolled").await;

    app.click("sidebar.settings").await;
    app.route("/settings").await;
    app.node("screen.settings").await;
    app.click(&row).await;
    app.matching(json!({"id": TOP, "y_gt": at - ROUNDED, "y_lt": at + ROUNDED}))
        .await;
    app.shot("at-the-top").await;
}

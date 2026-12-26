use serde_json::json;

use crate::support::app::App;
use crate::support::arrow_windows::{wait_no_window, wait_open, wait_window};
use crate::support::daemon::Daemon;
use crate::support::env::{required, Env};
use crate::support::home::Home;
use crate::support::lifecycle::{open_in_app, start_from_page, wait_no_surface, wait_surface};
use crate::support::sandbox::ui_request;
use crate::support::upstream::Gate;

const TITLE: &str = "E2E Short App";

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn the_window_closes_with_the_run_that_serves_it_and_start_opens_it_again() {
    let env = Env::load("arrow_apps");
    let ns = required("QUIVER_E2E_SHORT_NS");
    let home = Home::fresh(&env, "arrow_apps_short");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    let gate = Gate::at(home.root.join("short.gate"));
    let identity = open_in_app(&mut app, &core, &ns).await;
    let surface = wait_surface(&core, &identity, true).await;
    assert_eq!(
        surface,
        json!({"title": TITLE, "mode": "static", "path": "/", "ready": true})
    );
    wait_open(&mut app, &[&ns]).await;
    wait_window(TITLE).await;

    let through = gate.open();
    wait_no_surface(&core, &identity).await;
    wait_open(&mut app, &[]).await;
    wait_no_window(TITLE).await;
    app.node("arrow.action.start").await;
    let (status, _) = ui_request(&home.socket(), &identity, "/", &[]).await;
    assert_eq!(status, 503);
    app.shot("short-ended").await;

    app.click("sidebar.mode.discover").await;
    let (recent, library) = (
        format!("home.recents.tile.{ns}"),
        format!("home.library.tile.{ns}"),
    );
    app.node(&recent).await;
    app.node(&library).await;
    app.scroll_to(&recent, "screen.home").await;
    app.bridge
        .hover(&recent)
        .await
        .expect("hover the Recents tile");
    app.matching(json!({"id": recent, "state_contains": "lifted"}))
        .await;
    app.shot("twin-tiles-one-lifted").await;
    let twin = app.node(&library).await;
    assert!(
        !twin.state.contains("lifted"),
        "{library} lifted with {recent}: {twin:?}"
    );
    app.scroll_to(&library, "screen.home").await;
    app.click(&library).await;
    app.node("screen.arrow").await;

    drop(through);
    let _again = Gate::at(home.root.join("short.gate"));
    start_from_page(&mut app, &ns).await;
    wait_surface(&core, &identity, true).await;
    wait_open(&mut app, &[&ns]).await;
    wait_window(TITLE).await;
}

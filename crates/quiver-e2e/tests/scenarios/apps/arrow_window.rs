use serde_json::json;

use crate::support::app::App;
use crate::support::arrow_windows::{wait_no_window, wait_open, wait_window};
use crate::support::arrows::wait_arrow;
use crate::support::desktop::window_manager::close;
use crate::support::events::process_end::end_of;
use crate::support::events::wait::{within, SHORT};
use crate::support::lifecycle::{start_from_page, wait_surface};
use crate::support::procs::{kill, pgrep};

#[path = "open_echo.rs"]
mod open_echo;

use open_echo::{OpenEcho, ECHO, SERVER};

const CORE: [&str; 2] = ["-f", "quiver[^ ]* daemon"];

#[tokio::test]
async fn the_window_leads_to_the_details_and_its_stop_ends_the_arrow() {
    let Some(mut open) = OpenEcho::start("arrow_window_stop").await else {
        return;
    };
    let namespace = open.namespace.clone();
    let window = format!("arrow-window.{namespace}");
    let state = format!("arrow-window.{namespace}.state");
    let details = format!("arrow-window.{namespace}.details");
    let stop = format!("arrow-window.{namespace}.stop");
    assert_eq!(open.app.node(&window).await.label, ECHO);
    open.app
        .matching(json!({"id": state, "label_contains": "Running"}))
        .await;
    open.app.click("sidebar.mode.discover").await;
    open.app.gone("screen.arrow").await;
    open.app.click(&details).await;
    open.app.node("screen.arrow").await;
    open.app.node("arrow.action.stop").await;

    open.app.click(&stop).await;
    open.app.gone(&window).await;
    open.wait_stopped().await;
    open.app.node("arrow.action.start").await;
}

#[tokio::test]
async fn closing_the_window_stops_the_arrow() {
    let Some(mut open) = OpenEcho::start("arrow_window_close").await else {
        return;
    };
    close(ECHO);
    open.wait_stopped().await;
    open.app.node("arrow.action.start").await;
}

#[tokio::test]
async fn nothing_is_left_of_an_arrow_whose_core_was_killed() {
    let Some(open) = OpenEcho::start("arrow_window_killed").await else {
        return;
    };
    let cores = pgrep(&CORE);
    assert_eq!(cores.len(), 1, "{cores:?}");
    kill(cores[0]);
    within("Core to end", SHORT, end_of(cores[0])).await;
    open.app.quit().await;

    let mut app = App::launch(&open.env, &open.home).await;
    app.wait_ready().await;
    wait_arrow(&open.core, &open.identity, "at rest", |arrow| {
        arrow.state == "ready"
    })
    .await;
    within("its old process to end", SHORT, end_of(open.server)).await;
    assert_eq!(pgrep(&SERVER), Vec::<u32>::new());
    wait_no_window(ECHO).await;

    start_from_page(&mut app, &open.namespace).await;
    wait_surface(&open.core, &open.identity, true).await;
    wait_window(ECHO).await;
    wait_open(&mut app, &[&open.namespace]).await;
    assert_eq!(pgrep(&SERVER).len(), 1);
    app.shot("started-again").await;
}

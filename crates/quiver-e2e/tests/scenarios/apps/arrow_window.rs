use crate::support::app::App;
use crate::support::arrow_windows::{wait_at_rest, wait_no_window, wait_open, wait_window};
use crate::support::arrows::wait_arrow;
use crate::support::desktop::window_manager::close;
use crate::support::events::process_end::end_of;
use crate::support::events::wait::{within, SHORT};
use crate::support::lifecycle::{start_from_page, wait_surface};
use crate::support::procs::{kill, pgrep};
use crate::support::screen::windows_titled;

#[path = "open_echo.rs"]
mod open_echo;

use open_echo::{OpenEcho, ECHO, SERVER};

const CORE: [&str; 2] = ["-f", "quiver[^ ]* daemon"];

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn the_page_of_an_arrow_with_a_window_says_that_it_runs_and_its_stop_ends_both() {
    let mut open = OpenEcho::start("arrow_window_stop").await;
    let namespace = open.namespace.clone();
    let window = format!("arrow-window.{namespace}");
    let bar = open.app.with_prefix("arrow-window.").await;
    let reported: Vec<_> = bar.iter().map(|node| (&node.id, &node.label)).collect();
    assert_eq!(reported, [(&window, &ECHO.to_owned())]);
    open.app.click("sidebar.mode.discover").await;
    open.app.gone("screen.arrow").await;
    open.app.click(&format!("sidebar.row.{namespace}")).await;
    open.app.node("screen.arrow").await;
    open.app.node(&window).await;

    open.app.click("arrow.action.stop").await;
    open.app.gone(&window).await;
    open.wait_stopped().await;
    open.app.node("arrow.action.start").await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn closing_the_window_stops_the_arrow() {
    let mut open = OpenEcho::start("arrow_window_close").await;
    close(ECHO);
    open.wait_stopped().await;
    open.app.node("arrow.action.start").await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_arrow_whose_core_was_killed_is_stopped_and_opens_again() {
    let open = OpenEcho::start("arrow_window_killed").await;
    let cores = pgrep(&CORE);
    assert_eq!(cores.len(), 1, "{cores:?}");
    kill(cores[0]);
    within("Core to end", SHORT, end_of(cores[0])).await;
    open.app.quit().await;

    let mut app = App::launch(&open.env, &open.home).await;
    app.wait_ready().await;
    wait_arrow(&open.core, &open.identity, "detached", |arrow| {
        arrow.state == "detached"
    })
    .await;
    wait_no_window(ECHO).await;
    app.click(&format!("sidebar.row.{}", open.namespace)).await;
    app.click("arrow.action.stop").await;
    wait_arrow(&open.core, &open.identity, "at rest", |arrow| {
        arrow.state == "ready"
    })
    .await;
    within("its old process to end", SHORT, end_of(open.server)).await;
    assert_eq!(pgrep(&SERVER), Vec::<u32>::new());
    wait_at_rest(&mut app, &open.identity).await;
    wait_no_window(ECHO).await;

    start_from_page(&mut app, &open.namespace).await;
    wait_surface(&open.core, &open.identity, true).await;
    wait_window(ECHO).await;
    wait_open(&mut app, &[&open.namespace]).await;
    assert_eq!(windows_titled(ECHO).len(), 1);
    assert_eq!(pgrep(&SERVER).len(), 1);
    app.shot("started-again").await;
}

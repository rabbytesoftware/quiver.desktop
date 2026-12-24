use crate::support::app::App;
use crate::support::arrows::wait_arrow;
use crate::support::daemon::Daemon;
use crate::support::env::{required, Env};
use crate::support::events::process_end::end_of;
use crate::support::events::wait::{within, LONG, SHORT};
use crate::support::home::Home;
use crate::support::lifecycle::{execute, install};
use crate::support::procs::alive;

#[tokio::test]
async fn an_arrow_without_a_window_runs_on_while_quiver_is_closed() {
    let Some(env) = Env::load("quit_and_return") else {
        return;
    };
    let supervised = required("QUIVER_E2E_FIXTURE_NS");
    let home = Home::fresh(&env, "quit_and_return");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    let arrow = install(&core, &supervised).await;
    execute(&core, &arrow).await;
    let pid = wait_arrow(&core, &arrow, "running", |arrow| {
        arrow.pid().is_some_and(|pid| pid > 0)
    })
    .await
    .pid()
    .expect("its process");

    app.quit().await;
    assert!(alive(pid), "the arrow ended with Quiver");

    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let again = wait_arrow(&core, &arrow, "still running", |arrow| {
        arrow.state == "running"
    })
    .await;
    assert_eq!(again.pid(), Some(pid));
    app.click(&format!("sidebar.row.{supervised}")).await;
    app.shot("still-running").await;
    app.click("arrow.action.stop").await;
    within("the arrow's process to end", SHORT, end_of(pid)).await;
    wait_arrow(&core, &arrow, "stopped", |arrow| arrow.state == "ready").await;
    app.node("arrow.action.start").await;
    within("Quiver to close", LONG, app.quit()).await;
}

use crate::support::app::App;
use crate::support::arrows::wait_arrow;
use crate::support::events::process_end::end_of;
use crate::support::events::wait::{within, SHORT};
use crate::support::left_running::LeftRunning;
use crate::support::older_core::write_as_an_older_core;

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_arrow_an_older_core_started_runs_on_and_can_be_stopped() {
    let left = LeftRunning::start("started_by_an_older_core").await;
    let (core, arrow) = (&left.core, &left.identity);
    write_as_an_older_core(&left.home, left.pid, left.pid);

    let mut app = App::launch(&left.env, &left.home).await;
    app.wait_ready().await;
    let found = wait_arrow(core, arrow, "running", |arrow| arrow.state == "running").await;
    assert_eq!(found.pid(), Some(left.pid));
    app.until_state("the arrow to be shown as running", |state| {
        state["arrowStates"][arrow] == "running"
    })
    .await;
    app.click(&format!("sidebar.row.{}", left.namespace)).await;
    app.node("arrow.action.stop").await;
    app.shot("still-running").await;

    app.click("arrow.action.stop").await;
    within("the arrow's process to end", SHORT, end_of(left.pid)).await;
    wait_arrow(core, arrow, "stopped", |arrow| arrow.state == "ready").await;
    app.node("arrow.action.start").await;
}

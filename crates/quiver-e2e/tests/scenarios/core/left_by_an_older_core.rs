use serde_json::json;

use crate::support::app::App;
use crate::support::arrows::wait_arrow;
use crate::support::events::process_end::end_of;
use crate::support::events::wait::{within, SHORT};
use crate::support::left_running::LeftRunning;
use crate::support::older_core::write_as_an_older_core;
use crate::support::procs::{alive, kill};
use crate::support::refused_stop::refused_stop;

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn a_program_an_older_core_started_is_never_ended_and_stop_waits_for_its_end() {
    let left = LeftRunning::start("left_by_an_older_core").await;
    let (core, arrow) = (&left.core, &left.identity);
    write_as_an_older_core(&left.home, left.pid, left.pid);

    let mut app = App::launch(&left.env, &left.home).await;
    app.wait_ready().await;
    wait_arrow(core, arrow, "detached", |arrow| arrow.state == "detached").await;
    let glyph = format!("sidebar.row.{}.glyph", left.namespace);
    app.matching(json!({"id": glyph, "label_contains": "needs-attention"}))
        .await;
    assert!(alive(left.pid), "Core ended a program it can't recognise");
    app.click(&format!("sidebar.row.{}", left.namespace)).await;
    app.node("arrow.action.stop").await;
    app.shot("needs-attention").await;

    app.click("arrow.action.stop").await;
    let reason = refused_stop(core, arrow).await;
    wait_arrow(core, arrow, "detached again", |arrow| {
        arrow.state == "detached"
    })
    .await;
    let told = format!("Couldn't stop E2E Supervised: {reason}");
    app.matching(json!({"id": "arrow.notice", "label_contains": told}))
        .await;
    assert!(alive(left.pid), "the refused stop ended the program");
    app.shot("stop-refused").await;

    kill(left.pid);
    within("the arrow's program to end", SHORT, end_of(left.pid)).await;
    app.click("arrow.action.stop").await;
    wait_arrow(core, arrow, "ready", |arrow| arrow.state == "ready").await;
    app.click("arrow.action.start").await;
    let started = wait_arrow(core, arrow, "running again", |arrow| {
        arrow.state == "running" && arrow.pid().is_some()
    });
    assert_ne!(started.await.pid(), Some(left.pid));
    app.shot("started-again").await;
}

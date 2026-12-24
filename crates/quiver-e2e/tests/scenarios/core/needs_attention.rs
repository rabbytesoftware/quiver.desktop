use serde_json::{json, Value};
use tokio::process::Command;

use crate::support::app::App;
use crate::support::arrows::wait_arrow;
use crate::support::events::process_end::end_of;
use crate::support::events::wait::{within, LONG, SHORT};
use crate::support::left_running::LeftRunning;
use crate::support::lifecycle::runtime_of;
use crate::support::older_core::write_as_an_older_core;
use crate::support::procs::kill;

const LONGER_THAN_THE_RUN: &str = "3000";

fn is_a_refused_stop(last: &Value) -> bool {
    last["method"] == "_stop" && last["outcome"] == "failed"
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_arrow_whose_number_another_has_asks_for_attention() {
    let left = LeftRunning::start("needs_attention").await;
    let (core, arrow) = (&left.core, &left.identity);
    kill(left.pid);
    within("the arrow's process to end", SHORT, end_of(left.pid)).await;
    let mut stranger = Command::new("sleep")
        .arg(LONGER_THAN_THE_RUN)
        .kill_on_drop(true)
        .spawn()
        .expect("start a stranger");
    let other = stranger.id().expect("its number");
    write_as_an_older_core(&left.home, left.pid, other);

    let mut app = App::launch(&left.env, &left.home).await;
    app.wait_ready().await;
    wait_arrow(core, arrow, "detached", |arrow| arrow.state == "detached").await;
    let row = format!("sidebar.row.{}", left.namespace);
    app.matching(json!({"id": format!("{row}.glyph"), "label_contains": "needs-attention"}))
        .await;
    app.shot("needs-attention").await;
    app.click(&row).await;
    app.click("arrow.action.stop").await;
    core.until("the stop to be refused", LONG, || async {
        let runtime = runtime_of(core, arrow).await;
        is_a_refused_stop(&runtime["last_return"]).then_some(())
    })
    .await;
    wait_arrow(core, arrow, "detached again", |arrow| {
        arrow.state == "detached"
    })
    .await;
    app.node("arrow.notice").await;
    app.shot("stop-refused").await;
    let ended = stranger.try_wait().expect("look at the stranger");
    assert_eq!(ended, None, "a stranger was ended");
}

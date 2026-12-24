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

fn why_the_stop_was_refused(last: &Value) -> Option<String> {
    if last["method"] != "_stop" || last["outcome"] != "failed" {
        return None;
    }
    let mut steps = last["steps"].as_array()?.iter();
    let failed = steps.find(|step| step["status"] == "failed")?;
    let reason = failed["error"].as_str();
    reason.filter(|told| !told.is_empty()).map(String::from)
}

async fn wait_state(
    app: &mut App,
    arrow: &str,
    wanted: &str,
) {
    app.until_state(&format!("the arrow to be {wanted}"), |state| {
        state["arrowStates"][arrow] == wanted
    })
    .await;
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
    let glyph = format!("sidebar.row.{}.glyph", left.namespace);
    app.matching(json!({"id": glyph, "label_contains": "needs-attention"}))
        .await;
    app.shot("needs-attention").await;
    app.click(&format!("sidebar.row.{}", left.namespace)).await;
    app.click("arrow.action.stop").await;
    wait_state(&mut app, arrow, "stopping").await;
    let stop = core.until("the stop to be refused", LONG, || async {
        let runtime = runtime_of(core, arrow).await;
        why_the_stop_was_refused(&runtime["last_return"])
    });
    let reason = stop.await;
    wait_arrow(core, arrow, "detached again", |arrow| {
        arrow.state == "detached"
    })
    .await;
    wait_state(&mut app, arrow, "detached").await;
    let ended = stranger.try_wait().expect("look at the stranger");
    assert_eq!(ended, None, "a stranger was ended");
    app.shot("stop-refused").await;
    app.matching(json!({"id": "arrow.notice", "label_contains": reason}))
        .await;
}

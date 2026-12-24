use std::process::Command;

use serde_json::{json, Value};

use crate::support::app::App;
use crate::support::arrows::wait_arrow;
use crate::support::core_update::daemons;
use crate::support::daemon::Daemon;
use crate::support::env::{required, Env};
use crate::support::events::process_end::end_of;
use crate::support::events::wait::{within, LONG, SHORT};
use crate::support::home::Home;
use crate::support::lifecycle::{execute, install, runtime_of};
use crate::support::procs::kill;

const LONGER_THAN_THE_RUN: &str = "3000";

fn give_its_number_to_another(
    home: &Home,
    own: u32,
    other: u32,
) {
    let store = home.quiver().join("state").join("events");
    let done = Command::new("python3")
        .arg(required("QUIVER_E2E_NUMBER_OF_ANOTHER"))
        .arg(store)
        .args([own.to_string(), other.to_string()])
        .output()
        .expect("run python3");
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success(), "{said}");
}

fn is_a_refused_stop(last: &Value) -> bool {
    last["method"] == "_stop" && last["outcome"] == "failed"
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_arrow_whose_number_another_has_asks_for_attention() {
    let env = Env::load("needs_attention");
    let supervised = required("QUIVER_E2E_FIXTURE_NS");
    let home = Home::fresh(&env, "needs_attention");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    let arrow = install(&core, &supervised).await;
    execute(&core, &arrow).await;
    let running = wait_arrow(&core, &arrow, "running", |arrow| arrow.pid().is_some());
    let pid = running.await.pid().expect("its process");

    let cores = daemons();
    assert_eq!(cores.len(), 1, "{cores:?}");
    app.quit().await;
    within("Core to end", SHORT, end_of(cores[0])).await;
    kill(pid);
    within("the arrow's process to end", SHORT, end_of(pid)).await;
    let mut stranger = tokio::process::Command::new("sleep")
        .arg(LONGER_THAN_THE_RUN)
        .kill_on_drop(true)
        .spawn()
        .expect("start a stranger");
    let other = stranger.id().expect("its number");
    give_its_number_to_another(&home, pid, other);

    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    wait_arrow(&core, &arrow, "detached", |arrow| arrow.state == "detached").await;
    let glyph = format!("sidebar.row.{supervised}.glyph");
    app.matching(json!({"id": glyph, "label_contains": "needs-attention"}))
        .await;
    app.shot("needs-attention").await;
    app.click(&format!("sidebar.row.{supervised}")).await;
    app.click("arrow.action.stop").await;
    core.until("the stop to be refused", LONG, || async {
        let runtime = runtime_of(&core, &arrow).await;
        is_a_refused_stop(&runtime["last_return"]).then_some(())
    })
    .await;
    wait_arrow(&core, &arrow, "detached again", |arrow| {
        arrow.state == "detached"
    })
    .await;
    app.node("arrow.notice").await;
    app.shot("stop-refused").await;
    let ended = stranger.try_wait().expect("look at the stranger");
    assert_eq!(ended, None, "a stranger was ended");
}

use std::process::Command;

use serde_json::json;

use crate::support::app::App;
use crate::support::arrows::wait_arrow;
use crate::support::core_update::daemons;
use crate::support::daemon::Daemon;
use crate::support::env::{required, Env};
use crate::support::events::process_end::end_of;
use crate::support::events::wait::{within, SHORT};
use crate::support::home::Home;
use crate::support::lifecycle::{execute, install};
use crate::support::procs::alive;

fn keep_as_an_older_core_did(home: &Home) {
    let store = home.quiver().join("state").join("events");
    let done = Command::new("python3")
        .arg(required("QUIVER_E2E_WITHOUT_BIRTHS"))
        .arg(store)
        .output()
        .expect("run python3");
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success(), "{said}");
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_arrow_core_is_not_sure_of_asks_for_attention() {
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
    assert!(alive(pid), "the arrow ended with Core");
    keep_as_an_older_core_did(&home);

    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    wait_arrow(&core, &arrow, "detached", |arrow| arrow.state == "detached").await;
    let glyph = format!("sidebar.row.{supervised}.glyph");
    app.matching(json!({"id": glyph, "label_contains": "needs-attention"}))
        .await;
    app.shot("needs-attention").await;
    app.click(&format!("sidebar.row.{supervised}")).await;
    app.node("arrow.action.stop").await;
}

use serde_json::json;
use tokio::process::Command;

use crate::support::app::App;
use crate::support::arrows::wait_arrow;
use crate::support::checks::queue::wait_job;
use crate::support::core_update::daemons;
use crate::support::daemon::{enc, Daemon};
use crate::support::env::Env;
use crate::support::events::process_end::end_of;
use crate::support::events::wait::{within, SHORT};
use crate::support::home::Home;
use crate::support::lifecycle::install;
use crate::support::upstream::{Gate, Upstream};

const REPO: &str = "rabbytesoftware/e2e-desktop";
const DESKTOP: &str = "github.com/rabbytesoftware/e2e-desktop";
const NEXT: &str = "github.com/rabbytesoftware/e2e-desktop@beta";
const TOLD: &str = "Waiting for E2E Desktop to close";
const LONGER_THAN_THE_RUN: &str = "3000";

async fn wait_told(app: &mut App) {
    app.click("sidebar.mode.downloads").await;
    app.matching(json!({"id": "downloads.progress", "label_contains": TOLD}))
        .await;
    app.click(&format!("sidebar.row.{DESKTOP}")).await;
    app.matching(json!({"id": "arrow.progress", "label_contains": TOLD}))
        .await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn a_switch_waits_for_the_open_app_and_goes_on_once_it_is_closed() {
    let env = Env::load("switch_waits");
    let upstream = Upstream::load();
    let home = Home::fresh(&env, "switch_waits");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    let desktop = install(&core, DESKTOP).await;
    upstream.publish_repo_tag(REPO, "beta-1.0");

    let folder = home.quiver().join("namespaces").join(&desktop);
    let gate = Gate::at(folder.join("update.gate"));
    let path = format!("/v0/arrow/{}/switch", enc(&desktop));
    let asked = core.post(&path, Some(json!({"selector": "beta"}))).await;
    let asked = asked.expect("ask for the switch");
    assert_eq!(asked.status, 202, "{}", asked.body);
    gate.reached().await;
    let mut opened = Command::new(folder.join("e2e-desktop"))
        .arg(LONGER_THAN_THE_RUN)
        .kill_on_drop(true)
        .spawn()
        .expect("open the app outside Quiver");
    drop(gate.open());

    let waiting = wait_job(&core, DESKTOP, "waiting for the app", |job| {
        job["waiting_for"] == desktop
    });
    assert_eq!(waiting.await["stage"], "installing");
    wait_told(&mut app).await;
    app.shot("waiting").await;

    let cores = daemons();
    assert_eq!(cores.len(), 1, "{cores:?}");
    app.quit().await;
    within("Core to end", SHORT, end_of(cores[0])).await;
    let ended = opened.try_wait().expect("look at the open app");
    assert_eq!(ended, None, "the open app ended with Quiver");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    wait_told(&mut app).await;
    app.shot("waiting-after-the-restart").await;

    opened.kill().await.expect("close the app");
    wait_job(&core, DESKTOP, "switched", |job| {
        job["verb"] == "switch" && job["stage"] == "done"
    })
    .await;
    wait_arrow(&core, NEXT, "the version it was switched to", |arrow| {
        arrow.state == "ready" && arrow.resolved_ref.as_deref() == Some("beta-1.0")
    })
    .await;
    wait_arrow(&core, &desktop, "out of the library", |arrow| {
        !arrow.user_installed
    })
    .await;
    app.gone("arrow.progress").await;
}

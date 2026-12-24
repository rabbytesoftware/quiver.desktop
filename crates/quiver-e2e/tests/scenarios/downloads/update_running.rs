use crate::support::app::App;
use crate::support::arrows::{check_now, wait_arrow};
use crate::support::checks::queue::wait_done;
use crate::support::checks::server::state_of;
use crate::support::daemon::Daemon;
use crate::support::env::Env;
use crate::support::events::process_end::end_of;
use crate::support::events::wait::{within, SHORT};
use crate::support::home::Home;
use crate::support::lifecycle::{execute, install};
use crate::support::procs::alive;
use crate::support::upstream::Upstream;

const LIVE: &str = "github.com/rabbytesoftware/e2e-live";
const REPO: &str = "rabbytesoftware/e2e-live";
const NEXT: &str = "stable-1.1";

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_arrow_runs_on_until_its_update_is_downloaded() {
    let env = Env::load("update_running");
    let upstream = Upstream::load();
    let home = Home::fresh(&env, "update_running");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    let live = install(&core, LIVE).await;
    execute(&core, &live).await;
    let running = wait_arrow(&core, &live, "running", |arrow| arrow.pid().is_some()).await;
    let pid = running.pid().expect("its process");

    let gate = upstream.hold(REPO, NEXT, "payload.bin");
    upstream.publish_repo_tag(REPO, NEXT);
    check_now(&core, &live).await;
    app.click(&format!("sidebar.row.{LIVE}")).await;
    app.click("arrow.open-settings").await;
    app.click("arrow.settings.version").await;
    app.click("arrow.settings.update").await;
    gate.reached().await;
    assert_eq!(state_of(&core, &live).await, "running");
    assert!(alive(pid), "the update stopped it before its download");
    app.node("arrow.progress").await;
    app.shot("running-while-it-downloads").await;

    let _through = gate.open();
    within("the old process to end", SHORT, end_of(pid)).await;
    wait_done(&core, LIVE).await;
    wait_arrow(&core, &live, "updated", |arrow| {
        arrow.resolved_ref.as_deref() == Some(NEXT) && arrow.available.is_none()
    })
    .await;
    app.gone("arrow.action.update").await;
}

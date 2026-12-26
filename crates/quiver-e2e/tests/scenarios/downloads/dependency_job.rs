use crate::support::app::App;
use crate::support::arrows::wait_arrow;
use crate::support::checks::queue::{jobs, wait_done};
use crate::support::daemon::Daemon;
use crate::support::env::Env;
use crate::support::home::Home;
use crate::support::lifecycle::register;
use crate::support::upstream::Upstream;

const ARROW: &str = "github.com/rabbytesoftware/e2e-needs-tool";
const TOOL: &str = "github.com/rabbytesoftware/e2e-tool";
const PAYLOAD: &str = "payload.bin";
const BAR: &str = ".progress";
const SIZE_OF_BOTH: u64 = 8_000_000;

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_arrow_and_what_it_needs_are_one_job_with_one_bar() {
    let env = Env::load("dependency_job");
    let upstream = Upstream::load();
    let gate = upstream.hold("rabbytesoftware/e2e-needs-tool", "v1", PAYLOAD);
    let home = Home::fresh(&env, "dependency_job");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    let arrow = register(&core, ARROW).await;
    app.click(&format!("sidebar.row.{ARROW}")).await;
    app.click("arrow.action.install").await;
    gate.reached().await;
    let queued = jobs(&core).await;
    assert_eq!(queued.len(), 1, "{queued:?}");
    assert_eq!(queued[0]["total"], SIZE_OF_BOTH, "{queued:?}");
    let shown = app.with_prefix("").await;
    let bars = shown.iter().filter(|node| node.id.ends_with(BAR));
    let bars: Vec<&str> = bars.map(|bar| bar.id.as_str()).collect();
    assert_eq!(bars, ["arrow.progress"]);
    app.shot("one-bar").await;

    let _through = gate.open();
    wait_done(&core, ARROW).await;
    wait_arrow(&core, &arrow, "installed", |arrow| arrow.state == "ready").await;
    let tool = wait_arrow(&core, TOOL, "installed", |tool| tool.state == "ready").await;
    assert!(!tool.user_installed, "nobody asked for it: {tool:?}");
    assert_eq!(jobs(&core).await.len(), 1);
    app.gone("arrow.progress").await;
    app.gone("arrow.action.install").await;
}

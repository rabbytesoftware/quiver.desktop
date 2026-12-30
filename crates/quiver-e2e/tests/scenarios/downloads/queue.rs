use serde_json::json;

use crate::support::app::App;
use crate::support::arrows::wait_arrow;
use crate::support::checks::partial::wait_kept;
use crate::support::checks::runs::{wait_download, wait_ended};
use crate::support::daemon::Daemon;
use crate::support::env::Env;
use crate::support::events::process_end::end_of;
use crate::support::events::wait::{within, SHORT};
use crate::support::home::Home;
use crate::support::lifecycle::register;
use crate::support::procs::pgrep;
use crate::support::upstream::{Gate, Upstream};

const HALF: u64 = 2_000_000;
const FROM_THE_HALF: &str = "bytes=2000000-";
const ARROWS: [&str; 3] = [
    "github.com/rabbytesoftware/e2e-download-1",
    "github.com/rabbytesoftware/e2e-download-2",
    "github.com/rabbytesoftware/e2e-download-3",
];
const PAYLOAD: &str = "payload.bin";

fn row(arrow: &str) -> String {
    format!("sidebar.row.{arrow}")
}

async fn has_mark(
    app: &mut App,
    arrow: &str,
    mark: &str,
) {
    let id = format!("{}.glyph", row(arrow));
    app.matching(json!({"id": id, "label_contains": mark}))
        .await;
}

async fn restart_core(
    app: &mut App,
    core: &Daemon,
) {
    let running = pgrep(&["-f", "quiver[^ ]* daemon"]);
    assert_eq!(running.len(), 1, "{running:?}");
    let asked = core.post("/v0/system/shutdown", None).await;
    assert_eq!(asked.expect("ask Core to stop").status, 200);
    within("Core to stop", SHORT, end_of(running[0])).await;
    app.click("sidebar.notice.retry").await;
    app.gone("sidebar.notice").await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn a_line_of_downloads_goes_on_after_a_pause_a_move_and_a_restart_of_core() {
    let env = Env::load("queue");
    let upstream = Upstream::load();
    let home = Home::fresh(&env, "queue");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    let mut gates = Vec::new();
    for arrow in ARROWS {
        let (_, repo) = arrow.split_once('/').expect("a namespace");
        gates.push(upstream.hold(repo, "v1", PAYLOAD));
        register(&core, arrow).await;
        app.click(&row(arrow)).await;
        app.click("arrow.action.install").await;
        app.node("arrow.progress").await;
    }
    gates[0].reached().await;

    app.click(&row(ARROWS[0])).await;
    app.click("arrow.job.pause").await;
    app.node("arrow.job.resume").await;
    wait_download(&core, ARROWS[0], "paused").await;
    has_mark(&mut app, ARROWS[0], "download-at-rest").await;
    gates[1].reached().await;
    has_mark(&mut app, ARROWS[1], "downloading").await;
    app.shot("paused").await;
    app.click(&row(ARROWS[2])).await;
    app.click("arrow.job.now").await;
    let first = wait_download(&core, ARROWS[2], "loading").await;
    assert_eq!(first["place"], 0, "{first}");
    gates[2].reached().await;
    let held = "/rabbytesoftware/e2e-download-3/releases/download/v1/payload.bin";
    assert_eq!(upstream.last_range(held), None);
    app.matching(json!({"id": "arrow.progress", "label_contains": "Downloading"}))
        .await;
    has_mark(&mut app, ARROWS[2], "downloading").await;
    has_mark(&mut app, ARROWS[1], "download-at-rest").await;
    app.shot("last-one-first").await;

    wait_kept(&home, "e2e-download-3", HALF).await;
    restart_core(&mut app, &core).await;
    for arrow in [ARROWS[2], ARROWS[0], ARROWS[1]] {
        app.click(&row(arrow)).await;
        app.click("arrow.action.install").await;
        app.node("arrow.progress").await;
    }
    app.click(&row(ARROWS[2])).await;
    gates[2].reached().await;
    let asked = upstream.last_range(held);
    assert_eq!(asked.as_deref(), Some(FROM_THE_HALF));
    app.node("arrow.progress").await;
    app.shot("after-the-restart").await;

    let _through: Vec<_> = gates.iter().map(Gate::open).collect();
    for arrow in ARROWS {
        let ended = wait_ended(&core, arrow, "_install").await;
        assert_eq!(ended["outcome"], "success", "{ended}");
        wait_arrow(&core, arrow, "installed", |arrow| arrow.state == "ready").await;
    }
    app.gone("arrow.progress").await;
}

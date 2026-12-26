use serde_json::json;

use crate::support::app::App;
use crate::support::arrows::{check_now, runtime, wait_arrow};
use crate::support::core_update::Setup;
use crate::support::daemon::Daemon;
use crate::support::env::{required, Env};
use crate::support::events::process_end::end_of;
use crate::support::events::wait::{within, SHORT};
use crate::support::home::Home;
use crate::support::lifecycle::{execute, install, register};
use crate::support::upstream::{Gate, ReleaseOptions, Upstream};

const SLOW: &str = "github.com/rabbytesoftware/e2e-slow";

async fn glyph(
    app: &mut App,
    ns: &str,
    kind: &str,
) {
    app.matching(json!({"id": format!("sidebar.row.{ns}.glyph"), "label_contains": kind}))
        .await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn sidebar_rows_show_the_glyph_of_their_state() {
    let env = Env::load("glyphs");
    let upstream = Upstream::load();
    let updatable = required("QUIVER_E2E_UPDATABLE_NS");
    let home = Home::fresh(&env, "glyphs");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());

    let slow = register(&core, SLOW).await;
    app.node(&format!("sidebar.row.{SLOW}")).await;
    assert!(app
        .find(&format!("sidebar.row.{SLOW}.glyph"))
        .await
        .is_none());
    let gate = Gate::at(home.root.join("slow.gate"));
    assert_eq!(runtime(&core, &slow, "install").await, 202);
    glyph(&mut app, SLOW, "busy").await;
    app.shot("glyph-busy").await;
    let _through = gate.open();
    wait_arrow(&core, &slow, "installed", |a| a.state == "ready").await;
    app.gone(&format!("sidebar.row.{SLOW}.glyph")).await;

    execute(&core, &slow).await;
    glyph(&mut app, SLOW, "running").await;
    app.shot("glyph-running").await;

    let identity = install(&core, &updatable).await;
    upstream.publish_repo_tag("rabbytesoftware/e2e-updatable", "stable-1.1");
    check_now(&core, &identity).await;
    glyph(&mut app, &updatable, "update-available").await;
    app.shot("glyph-update-available").await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_arrow_that_ran_through_a_swap_of_core_still_shows_as_running_and_stops() {
    let mut s = Setup::start("glyphs_swap").await;
    let fixture = required("QUIVER_E2E_FIXTURE_NS");
    let v2 = s.tags[1].clone();
    glyph(&mut s.app, &fixture, "running").await;
    s.offer(&v2, ReleaseOptions::default()).await;
    s.app.click("settings.core.update").await;
    s.run().swapped_to(&v2).await;
    let core = s.core.clone();
    let after = wait_arrow(&core, &fixture, "taken back", |a| a.state == "running").await;
    assert_eq!(after.pid(), Some(s.supervised_pid));
    glyph(&mut s.app, &fixture, "running").await;
    s.app.shot("glyph-after-a-swap").await;

    s.app.click(&format!("sidebar.row.{fixture}")).await;
    s.app.click("arrow.action.stop").await;
    within("its process to end", SHORT, end_of(s.supervised_pid)).await;
    s.app.gone(&format!("sidebar.row.{fixture}.glyph")).await;
}

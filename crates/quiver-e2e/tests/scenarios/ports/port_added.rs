use std::path::PathBuf;

use crate::support::app::App;
use crate::support::arrows::{check_now, wait_arrow};
use crate::support::daemon::Daemon;
use crate::support::env::{required, Env};
use crate::support::home::Home;
use crate::support::lifecycle::install;
use crate::support::upstream::Upstream;

const SERVER: &str = "github.com/rabbytesoftware/e2e-server";
const REPO: &str = "rabbytesoftware/e2e-server";
const NEXT: &str = "stable-1.1";

async fn stop(
    app: &mut App,
    core: &Daemon,
    server: &str,
) {
    app.click("arrow.action.stop").await;
    wait_arrow(core, server, "stopped", |arrow| arrow.state == "ready").await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn only_the_port_a_new_version_adds_is_asked_about() {
    let env = Env::load("port_added");
    let upstream = Upstream::load();
    let home = Home::fresh(&env, "port_added");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    let server = install(&core, SERVER).await;
    app.click(&format!("sidebar.row.{SERVER}")).await;
    app.click("arrow.action.start").await;
    app.node("consent.port.GAME_PORT").await;
    app.click("consent.confirm").await;
    stop(&mut app, &core, &server).await;

    let arrows = PathBuf::from(required("QUIVER_E2E_ARROWS"));
    let manifest = arrows.join("e2e-server/ARROW.next.md");
    upstream.publish_manifest(REPO, NEXT, &manifest);
    check_now(&core, &server).await;
    app.click("arrow.action.update").await;
    wait_arrow(&core, &server, "updated", |arrow| {
        arrow.resolved_ref.as_deref() == Some(NEXT) && arrow.state == "ready"
    })
    .await;

    app.click("arrow.action.start").await;
    app.node("consent.port.QUERY_PORT").await;
    let asked = app.with_prefix("consent.port.").await;
    assert_eq!(asked.len(), 1, "{asked:?}");
    app.shot("only-the-new-port").await;
    app.click("consent.confirm").await;
    stop(&mut app, &core, &server).await;
}

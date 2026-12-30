use serde_json::json;

use crate::support::app::App;
use crate::support::arrows::wait_arrow;
use crate::support::daemon::Daemon;
use crate::support::env::Env;
use crate::support::home::Home;
use crate::support::lifecycle::register;
use crate::support::upstream::Gate;

const SLOW: &str = "github.com/rabbytesoftware/e2e-slow";
const ACTIONS: &str = "arrow.action.";

async fn actions(app: &mut App) -> Vec<String> {
    let shown = app.with_prefix(ACTIONS).await;
    let mut names: Vec<String> = shown
        .iter()
        .filter_map(|node| node.id.strip_prefix(ACTIONS))
        .map(String::from)
        .collect();
    names.sort();
    names
}

async fn assert_not_shown(
    app: &mut App,
    ids: &[&str],
) {
    for id in ids {
        assert!(app.find(id).await.is_none(), "{id} is on the page");
    }
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn the_banner_follows_the_arrow_through_install_start_and_stop() {
    let env = Env::load("arrow_page");
    let home = Home::fresh(&env, "arrow_page");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    let slow = register(&core, SLOW).await;

    app.click(&format!("sidebar.row.{SLOW}")).await;
    app.node("arrow.action.install").await;
    assert_eq!(actions(&mut app).await, ["install"]);
    assert_not_shown(&mut app, &["arrow.progress"]).await;
    app.shot("page-not-installed").await;

    let gate = Gate::at(home.root.join("slow.gate"));
    app.click("arrow.action.install").await;
    app.matching(json!({"id": "arrow.progress", "state_contains": "Settle"}))
        .await;
    app.gone("arrow.action.install").await;
    let progress = app.node("arrow.progress").await;
    assert_eq!(progress.label, "Installing");
    app.shot("page-installing").await;
    let _through = gate.open();

    wait_arrow(&core, &slow, "installed", |arrow| arrow.state == "ready").await;
    app.gone("arrow.progress").await;
    app.node("arrow.action.start").await;
    assert_eq!(actions(&mut app).await, ["start"]);
    app.shot("page-installed").await;

    app.click("arrow.action.start").await;
    app.node("arrow.action.stop").await;
    app.gone("arrow.action.start").await;
    wait_arrow(&core, &slow, "running", |arrow| arrow.state == "running").await;
    assert_eq!(actions(&mut app).await, ["stop"]);
    app.shot("page-running").await;

    app.click("arrow.action.stop").await;
    app.node("arrow.action.start").await;
    wait_arrow(&core, &slow, "stopped", |arrow| arrow.state == "ready").await;
}

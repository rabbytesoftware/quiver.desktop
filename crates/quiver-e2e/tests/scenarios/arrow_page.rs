use serde_json::json;

use crate::support::app::App;
use crate::support::arrows::{has_a_queue, wait_arrow};
use crate::support::daemon::Daemon;
use crate::support::env::Env;
use crate::support::home::Home;
use crate::support::lifecycle::register;

const SLOW: &str = "github.com/rabbytesoftware/e2e-slow";
const UPDATABLE: &str = "github.com/rabbytesoftware/e2e-updatable";
const NOT_ADDED: &str = "github.com/rabbytesoftware/e2e-required";
const ACTIONS: &str = "arrow.action.";
const SETTINGS_CHANNEL: &str = "arrow.settings.version.channel";
const BANNER: &str = "arrow.hero.banner";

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
async fn the_banner_follows_the_arrow_through_install_start_and_stop() {
    let Some(env) = Env::load("arrow_page") else {
        return;
    };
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

    app.click("arrow.action.install").await;
    app.matching(json!({"id": "arrow.progress", "state_contains": "Settle"}))
        .await;
    app.gone("arrow.action.install").await;
    let progress = app.node("arrow.progress").await;
    assert_eq!(progress.label, "Installing");
    app.shot("page-installing").await;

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

async fn assert_version_can_be_picked(app: &mut App) {
    app.matching(json!({"id": SETTINGS_CHANNEL, "state_contains": "value="}))
        .await;
}

async fn assert_version_is_only_told(app: &mut App) {
    app.matching(json!({"id": "arrow.settings.version", "state_contains": "selected"}))
        .await;
    assert_not_shown(app, &[SETTINGS_CHANNEL]).await;
}

#[tokio::test]
async fn the_version_is_picked_on_the_page_before_adding_and_in_settings_after() {
    let Some(env) = Env::load("arrow_page_version") else {
        return;
    };
    let home = Home::fresh(&env, "arrow_page_version");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    register(&core, UPDATABLE).await;

    app.click(&format!("sidebar.row.{UPDATABLE}")).await;
    app.matching(json!({"id": BANNER, "label_contains": "E2E Updatable"}))
        .await;
    assert_not_shown(&mut app, &["arrow.version.channel", "arrow.settings"]).await;
    app.click("arrow.open-settings").await;
    app.click("arrow.settings.version").await;
    match has_a_queue(&core).await {
        true => assert_version_can_be_picked(&mut app).await,
        false => assert_version_is_only_told(&mut app).await,
    }
    app.shot("settings-version").await;
    app.bridge.key("escape").await.expect("press escape");
    app.gone("arrow.settings").await;

    app.enter_text("sidebar.search", NOT_ADDED).await;
    app.matching(json!({"id": BANNER, "label_contains": "E2E Required"}))
        .await;
    let channel = app.node("arrow.version.channel").await;
    assert_ne!(channel.state, "value=", "nothing is picked: {channel:?}");
    app.shot("page-not-in-library").await;
}

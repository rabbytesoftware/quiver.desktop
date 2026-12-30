use serde_json::{json, Value};

use crate::support::app::App;
use crate::support::daemon::Daemon;
use crate::support::env::Env;
use crate::support::events::wait::LONG;
use crate::support::home::Home;

const AUTO_REGISTER: &str = "settings.autoregister";
const DOWN: f32 = 300.0;
const CLEARLY: f32 = 20.0;

async fn configured(
    core: &Daemon,
    path: &[&str],
) -> Value {
    let reply = core.get("/v0/config").await.expect("GET /v0/config");
    let body = reply.json();
    path.iter()
        .fold(&body["configured"], |v, key| &v[*key])
        .clone()
}

async fn until_configured(
    home: &Home,
    core: &Daemon,
    path: &[&str],
    want: Value,
) {
    home.until(&format!("{} to be {want}", path.join(".")), LONG, || {
        let want = want.clone();
        async move { (configured(core, path).await == want).then_some(()) }
    })
    .await;
}

async fn retype(
    app: &mut App,
    id: &str,
    text: &str,
) {
    app.click(id).await;
    app.matching(json!({"id": id, "state_contains": "[focused]"}))
        .await;
    app.bridge.key("ctrl-a").await.expect("select all");
    app.bridge.type_text(None, text).await.expect("type");
    app.bridge.key("enter").await.expect("enter");
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn core_subsystems_are_settings_and_land_in_the_daemon() {
    let env = Env::load("core_settings");
    let home = Home::fresh(&env, "core_settings");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());

    app.click("sidebar.settings").await;
    app.click("settings.tab.developer").await;
    app.node(AUTO_REGISTER).await;
    let check = app.node("settings.config.version-check-interval").await;
    let held = configured(&core, &["arrows", "version_check_interval"]).await;
    assert!(
        check
            .state
            .contains(&format!("value={}", held.as_str().unwrap_or_default())),
        "{check:?} against {held}"
    );
    for id in ["fetch-timeout", "per-provider-limit", "port-forwarding"] {
        app.node(&format!("settings.config.{id}")).await;
    }
    app.shot("developer-core-settings").await;

    let interval = ["arrows", "version_check_interval"];
    retype(&mut app, "settings.config.version-check-interval", "12h").await;
    until_configured(&home, &core, &interval, json!("12h")).await;
    app.matching(
        json!({"id": "settings.config.version-check-interval", "state_contains": "value=12h"}),
    )
    .await;

    retype(&mut app, "settings.config.version-check-interval", "soon").await;
    app.matching(json!({"id": "settings.config.version-check-interval.description", "label_contains": "duration"}))
        .await;
    app.shot("developer-core-refused").await;
    assert_eq!(configured(&core, &interval).await, json!("12h"));

    let register = ["manifold", "fletcher", "enabled"];
    let before = configured(&core, &register).await;
    app.click(AUTO_REGISTER).await;
    until_configured(
        &home,
        &core,
        &register,
        json!(!before.as_bool().unwrap_or(true)),
    )
    .await;

    app.click("settings.config.version-check-interval.reset")
        .await;
    let defaults = core.get("/v0/config").await.expect("config").json()["defaults"]["arrows"]
        ["version_check_interval"]
        .clone();
    until_configured(&home, &core, &interval, defaults).await;

    let at = app.node(AUTO_REGISTER).await.y;
    let scrolled = app.bridge.scroll(AUTO_REGISTER, 0.0, DOWN).await;
    scrolled.expect("scroll");
    app.matching(json!({"id": AUTO_REGISTER, "y_lt": at - CLEARLY}))
        .await;
    retype(&mut app, "settings.config.per-provider-limit", "30").await;
    until_configured(&home, &core, &["search", "per_provider_limit"], json!(30)).await;
}

use serde_json::json;

use crate::support::app::App;
use crate::support::daemon::Daemon;
use crate::support::env::Env;
use crate::support::home::Home;
use crate::support::lifecycle::register;

const FORM: &str = "github.com/rabbytesoftware/e2e-form";

async fn close_with_escape(
    app: &mut App,
    dialog: &str,
) {
    app.bridge.key("escape").await.expect("press escape");
    app.gone(dialog).await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn settings_and_inspect_open_from_the_page_and_close_again() {
    let env = Env::load("modals");
    let home = Home::fresh(&env, "modals");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    register(&core, FORM).await;
    app.click(&format!("sidebar.row.{FORM}")).await;

    app.click("arrow.open-settings").await;
    app.click("arrow.settings.variables").await;
    for (field, value) in [("e2e_port", "value=5"), ("e2e_mode", "value=fast")] {
        let field = format!("arrow.settings.value.{field}");
        app.matching(json!({"id": field, "state_contains": value}))
            .await;
    }
    app.shot("settings-variables").await;
    app.click("arrow.settings.close").await;
    app.gone("arrow.settings").await;
    app.click("arrow.open-settings").await;
    app.node("arrow.settings").await;
    close_with_escape(&mut app, "arrow.settings").await;

    app.click("arrow.open-inspect").await;
    app.matching(json!({"id": "arrow.inspect.what-it-does", "state_contains": "selected"}))
        .await;
    app.shot("inspect-what-it-does").await;
    app.click("arrow.inspect.manifest").await;
    app.matching(json!({"id": "arrow.inspect.manifest", "state_contains": "selected"}))
        .await;
    app.shot("inspect-manifest").await;
    close_with_escape(&mut app, "arrow.inspect").await;
}

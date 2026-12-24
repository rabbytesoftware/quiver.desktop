use serde_json::json;

use crate::support::app::App;
use crate::support::arrows::channels;
use crate::support::daemon::Daemon;
use crate::support::desktop::native_menu::{choose, opened};
use crate::support::env::Env;
use crate::support::home::Home;
use crate::support::lifecycle::register;
use crate::support::upstream::Upstream;

const HOST: &str = "github.com";
const ADDED: &str = "rabbytesoftware/e2e-updatable";
const NOT_ADDED: &str = "rabbytesoftware/e2e-required";
const USUAL: &str = "stable";
const OTHER: &str = "beta";
const BANNER: &str = "arrow.hero.banner";
const ON_THE_PAGE: &str = "arrow.version.channel";
const IN_SETTINGS: &str = "arrow.settings.version.channel";

async fn wait_value(
    app: &mut App,
    picker: &str,
    channel: &str,
) {
    let state = format!("value={channel}");
    let shown = app.matching(json!({"id": picker, "state_contains": state}));
    assert_eq!(shown.await.state, state);
}

async fn pick_the_other(
    app: &mut App,
    core: &Daemon,
    picker: &str,
    repo: &str,
    nth: usize,
) {
    wait_value(app, picker, USUAL).await;
    app.click(picker).await;
    let offered = opened(app, nth).await;
    assert_eq!(offered, channels(core, &format!("{HOST}/{repo}")).await);
    choose(app, &offered, OTHER, nth).await;
    wait_value(app, picker, OTHER).await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn a_channel_is_picked_on_the_page_before_adding_and_in_settings_after() {
    let env = Env::load("version_picker");
    let upstream = Upstream::load();
    for repo in [ADDED, NOT_ADDED] {
        upstream.publish_repo_tag(repo, "beta-1.0");
    }
    let home = Home::fresh(&env, "version_picker");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    let added = format!("{HOST}/{ADDED}");
    register(&core, &added).await;

    app.click(&format!("sidebar.row.{added}")).await;
    app.matching(json!({"id": BANNER, "label_contains": "E2E Updatable"}))
        .await;
    assert!(
        app.find(ON_THE_PAGE).await.is_none(),
        "it is in the library"
    );
    assert!(app.find("arrow.settings").await.is_none(), "nobody asked");
    app.click("arrow.open-settings").await;
    app.click("arrow.settings.version").await;
    pick_the_other(&mut app, &core, IN_SETTINGS, ADDED, 1).await;
    app.shot("in-settings").await;
    app.bridge.key("escape").await.expect("press escape");
    app.gone("arrow.settings").await;

    let not_added = format!("{HOST}/{NOT_ADDED}");
    app.enter_text("sidebar.search", &not_added).await;
    app.matching(json!({"id": BANNER, "label_contains": "E2E Required"}))
        .await;
    pick_the_other(&mut app, &core, ON_THE_PAGE, NOT_ADDED, 2).await;
    app.shot("on-the-page").await;
}

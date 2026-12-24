use serde_json::json;

use crate::support::app::App;
use crate::support::arrows::{channels, wait_arrow, ArrowDetail};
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
const OTHER_VERSION: &str = "beta-1.0";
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

async fn wait_followed(
    core: &Daemon,
    namespace: &str,
) -> ArrowDetail {
    let identity = format!("{namespace}@{OTHER}");
    let what = format!("in the library at {OTHER_VERSION}");
    let row = wait_arrow(core, &identity, &what, |arrow| {
        arrow.user_installed && arrow.resolved_ref.as_deref() == Some(OTHER_VERSION)
    })
    .await;
    assert_eq!(row.namespace, identity);
    assert_eq!(row.selector_kind.as_deref(), Some("channel"));
    row
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn the_channel_picked_on_the_page_is_added_and_the_one_picked_in_settings_switched_to() {
    let env = Env::load("version_picker");
    let upstream = Upstream::load();
    for repo in [ADDED, NOT_ADDED] {
        upstream.publish_repo_tag(repo, OTHER_VERSION);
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
    app.click("arrow.settings.apply").await;
    app.gone("arrow.settings").await;
    let row = wait_followed(&core, &added).await;
    assert_eq!(row.state, "absent", "switching installed it");
    let before = format!("{added}@{USUAL}");
    wait_arrow(&core, &before, "out of the library", |arrow| {
        !arrow.user_installed
    })
    .await;

    let not_added = format!("{HOST}/{NOT_ADDED}");
    app.enter_text("sidebar.search", &not_added).await;
    app.matching(json!({"id": BANNER, "label_contains": "E2E Required"}))
        .await;
    pick_the_other(&mut app, &core, ON_THE_PAGE, NOT_ADDED, 2).await;
    app.shot("on-the-page").await;
    app.click("arrow.action.install").await;
    wait_followed(&core, &not_added).await;
    let identity = format!("{not_added}@{OTHER}");
    wait_arrow(&core, &identity, "installed", |arrow| {
        arrow.state == "ready"
    })
    .await;
}

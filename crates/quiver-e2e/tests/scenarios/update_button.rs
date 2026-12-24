use crate::support::app::App;
use crate::support::arrows::{check_now, wait_arrow};
use crate::support::daemon::Daemon;
use crate::support::env::{required, Env};
use crate::support::home::Home;
use crate::support::lifecycle::install;
use crate::support::upstream::Upstream;

const REPO: &str = "rabbytesoftware/e2e-updatable";
const NEWER: &str = "stable-1.1";
const UPDATE: &str = "arrow.action.update";

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn update_is_offered_for_a_newer_release_and_leaves_the_page_open() {
    let env = Env::load("update_button");
    let home = Home::fresh(&env, "update_button");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    let upstream = Upstream::load();
    let updatable = required("QUIVER_E2E_UPDATABLE_NS");
    let identity = install(&core, &updatable).await;
    app.click(&format!("sidebar.row.{updatable}")).await;
    app.node("arrow.readme").await;
    assert!(app.find(UPDATE).await.is_none(), "nothing newer is there");

    upstream.publish_repo_tag(REPO, NEWER);
    check_now(&core, &identity).await;
    wait_arrow(&core, &identity, "outdated", |arrow| {
        arrow.state == "outdated"
    })
    .await;
    app.node(UPDATE).await;
    app.shot("offered").await;

    app.click(UPDATE).await;
    wait_arrow(&core, &identity, "updated", |arrow| {
        let is_done = arrow.state == "ready" && arrow.active_run.is_none();
        is_done && arrow.resolved_ref.as_deref() == Some(NEWER) && arrow.available.is_none()
    })
    .await;
    app.gone(UPDATE).await;
    assert!(
        app.find("screen.arrow").await.is_some(),
        "the page went away"
    );
    app.shot("done").await;
}

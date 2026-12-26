use serde_json::json;

use crate::support::app::App;
use crate::support::arrows::{add, arrow, check_now, runtime, wait_arrow};
use crate::support::daemon::{enc, Daemon};
use crate::support::env::{required, Env};
use crate::support::home::Home;
use crate::support::upstream::Upstream;
use crate::support::NS_CORE;

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_outdated_self_arrow_gets_the_generic_outdated_badge() {
    let env = Env::load("generic_outdated_badge");
    let upstream = Upstream::load();
    let updatable = required("QUIVER_E2E_UPDATABLE_NS");
    let home = Home::fresh(&env, "generic_outdated_badge");
    home.show_own_components();
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());

    let versioned = arrow(&core, NS_CORE)
        .await
        .1
        .expect("quiver.core is in the catalog")
        .namespace;

    let variables = json!({"variables": {
        "QUIVER_RELEASE_ASSET_URL": "unused-for-install",
        "QUIVER_RELEASE_CHECKSUM": "unused-for-install",
    }});
    let install = core
        .post(
            &format!("/v0/runtime/{}/install", enc(&versioned)),
            Some(variables),
        )
        .await
        .expect("install");
    assert!(
        [200, 202].contains(&install.status),
        "install answered {}: {}",
        install.status,
        install.body
    );
    wait_arrow(&core, &versioned, "ready or outdated", |a| {
        a.state == "ready" || a.state == "outdated"
    })
    .await;

    wait_arrow(&core, &versioned, "outdated", |a| a.state == "outdated").await;

    assert!([200, 201].contains(&add(&core, &updatable).await));
    let identity = wait_arrow(&core, &updatable, "in the catalog", |_| true)
        .await
        .namespace;
    let install = runtime(&core, &identity, "install").await;
    assert!([200, 202].contains(&install), "install answered {install}");
    wait_arrow(&core, &identity, "installed", |a| a.state == "ready").await;
    upstream.publish_repo_tag("rabbytesoftware/e2e-updatable", "stable-1.1");
    check_now(&core, &identity).await;
    wait_arrow(&core, &identity, "outdated", |a| a.state == "outdated").await;

    app.scroll_to("home.library.view-all", "screen.home").await;
    app.click("home.library.view-all").await;
    app.route("/library").await;
    let badge = |ns: &str| json!({"id": format!("tile.{ns}.badge"), "label_contains": "Update"});
    let own = app.matching(badge(NS_CORE)).await;
    let ordinary = app.matching(badge(&updatable)).await;
    assert_eq!(
        own.label, ordinary.label,
        "the self-arrow's badge differs from an ordinary arrow's"
    );
    app.shot("outdated-badge").await;

    app.click(&format!("sidebar.row.{NS_CORE}")).await;
    app.node("arrow.action.update").await;
    app.shot("outdated-details").await;
}

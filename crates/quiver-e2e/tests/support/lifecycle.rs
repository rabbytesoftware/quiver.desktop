use serde_json::Value;

use super::app::App;
use super::arrows::{runtime, wait_arrow};
use super::daemon::{enc, Daemon};
use super::wait::{eventually, LONG};

pub async fn register(
    core: &Daemon,
    ns: &str,
) -> String {
    let reply = core
        .post(&format!("/v0/arrow/{}", enc(ns)), None)
        .await
        .expect("add arrow");
    assert!(
        [200, 201].contains(&reply.status),
        "adding {ns} answered {}: {}",
        reply.status,
        reply.body
    );
    wait_arrow(core, ns, "in the catalog", |_| true)
        .await
        .namespace
}

pub async fn install(
    core: &Daemon,
    ns: &str,
) -> String {
    let identity = register(core, ns).await;
    let status = runtime(core, &identity, "install").await;
    assert!(
        [200, 202].contains(&status),
        "installing {ns} answered {status}"
    );
    wait_arrow(core, &identity, "installed", |a| a.state == "ready").await;
    identity
}

pub async fn execute(
    core: &Daemon,
    identity: &str,
) {
    assert_eq!(runtime(core, identity, "execute").await, 202);
}

pub async fn runtime_of(
    core: &Daemon,
    identity: &str,
) -> Value {
    core.get(&format!("/v0/runtime/{}", enc(identity)))
        .await
        .expect("runtime read")
        .json()
}

pub async fn surface(
    core: &Daemon,
    identity: &str,
) -> Value {
    runtime_of(core, identity).await["active_run"]["surface"].clone()
}

pub async fn wait_surface(
    core: &Daemon,
    identity: &str,
    ready: bool,
) -> Value {
    eventually(
        &format!("{identity}: a surface with ready={ready}"),
        LONG,
        || async {
            let s = surface(core, identity).await;
            (s["ready"] == ready).then_some(s)
        },
    )
    .await
}

pub async fn wait_no_surface(
    core: &Daemon,
    identity: &str,
) {
    eventually(&format!("{identity}: no surface"), LONG, || async {
        surface(core, identity).await.is_null().then_some(())
    })
    .await;
}

pub async fn open_in_app(
    app: &mut App,
    core: &Daemon,
    ns: &str,
) -> String {
    let identity = install(core, ns).await;
    start_from_page(app, ns).await;
    identity
}

pub async fn start_from_page(
    app: &mut App,
    ns: &str,
) {
    app.click(&format!("sidebar.row.{ns}")).await;
    app.click("arrow.action.start").await;
    app.node("arrow.action.stop").await;
}

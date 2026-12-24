use serde_json::json;

use crate::support::app::App;
use crate::support::arrows::{arrow, library};
use crate::support::daemon::Daemon;
use crate::support::desktop::native_menu::{choose, opened};
use crate::support::env::{required, Env};
use crate::support::events::wait::LONG;
use crate::support::headless_core::HeadlessCore;
use crate::support::home::Home;
use crate::support::NS_DESKTOP;

const SWITCH: &str = "Switch to this connection";

async fn mint_code(api: &Daemon) -> String {
    let reply = api
        .post("/v0/auth/pairing", None)
        .await
        .expect("mint a pairing code");
    reply.json()["code"]
        .as_str()
        .unwrap_or_else(|| panic!("no code in {}", reply.body))
        .to_string()
}

async fn redeem(
    api: &Daemon,
    code: &str,
    device: &str,
) -> String {
    let body = json!({"code": code, "device_id": device, "label": "auto_register e2e"});
    let reply = api
        .post("/v0/auth/pairing/redeem", Some(body))
        .await
        .expect("redeem");
    reply.json()["token"]
        .as_str()
        .unwrap_or_else(|| panic!("no token in {}", reply.body))
        .to_string()
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn only_the_local_daemon_learns_about_the_desktop() {
    let env = Env::load("auto_register");
    let port = required("QUIVER_E2E_TCP_PORT");
    let port: u16 = port.parse().expect("a port in QUIVER_E2E_TCP_PORT");
    let home = Home::fresh(&env, "auto_register");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let local = Daemon::unix(home.socket());

    let registered = local
        .until("the local daemon to list quiver.desktop", LONG, || async {
            library(&local)
                .await
                .into_iter()
                .find(|(ns, _)| ns == NS_DESKTOP)
        })
        .await;
    assert!(
        !registered.1.is_empty(),
        "no selector filed for quiver.desktop"
    );
    let identity = format!("{NS_DESKTOP}@{}", registered.1[0]);
    assert!(arrow(&local, &identity)
        .await
        .1
        .is_some_and(|a| a.user_installed));

    let binary = home
        .until("the self-installed core", LONG, || async {
            home.self_binary().exists().then(|| home.self_binary())
        })
        .await;
    let remote = HeadlessCore::on_a_port(&env, "auto_register_remote", &binary, port).await;
    let before = remote.api.get("/v0/arrow?user_installed=true").await;
    assert!(
        before.is_ok_and(|r| r.status == 401 || r.status == 200),
        "the remote daemon should answer"
    );

    app.click("sidebar.tab.remote").await;
    app.route("/settings/remote").await;
    app.click("remote.add").await;
    app.node("remote.add.name").await;
    app.type_into("remote.add.name", "Lab").await;
    app.type_into("remote.add.url", &format!("http://127.0.0.1:{port}"))
        .await;
    app.click("remote.add.continue").await;
    app.node("remote.add.code").await;
    let ui_code = mint_code(&remote.api).await;
    app.type_into("remote.add.code", &ui_code).await;
    app.click("remote.add.submit").await;
    if app
        .bridge
        .wait_node("remote.add.code", false, 20_000)
        .await
        .is_err()
    {
        let out = remote.printed();
        let tail: Vec<&str> = out
            .lines()
            .rev()
            .filter(|l| !l.contains("GIN-debug"))
            .take(15)
            .collect();
        eprintln!("remote daemon output (newest first):\n{}", tail.join("\n"));
    }
    app.gone("remote.add.code").await;
    let row = app
        .matching(json!({"prefix": "remote.row.", "label_contains": "Lab"}))
        .await;
    app.shot("remote-added").await;

    let id = row.id.trim_start_matches("remote.row.").to_string();
    assert!(
        !row.state.contains("selected"),
        "adding a connection must not switch to it"
    );
    app.click(&format!("remote.row.{id}.menu")).await;
    let items = opened(&mut app, 1).await;
    choose(&mut app, &items, SWITCH, 1).await;
    app.signal(&format!("connection.ready:{id}")).await;
    app.signal(&format!("connection.announced:{id}")).await;
    app.shot("remote-active").await;

    let token = redeem(
        &remote.api,
        &mint_code(&remote.api).await,
        "auto-register-checker",
    )
    .await;
    let authed = remote.api.clone().with_bearer(&token);
    let catalog = authed.get("/v0/arrow").await.expect("remote catalog");
    assert_eq!(catalog.status, 200, "{}", catalog.body);
    assert!(
        !catalog.body.contains("quiver.desktop"),
        "the remote catalog lists the desktop: {}",
        catalog.body
    );
    assert!(library(&authed)
        .await
        .iter()
        .all(|(ns, _)| ns != NS_DESKTOP));

    let served = remote.printed();
    assert!(
        served.contains("/v0/auth/pairing/redeem"),
        "the remote daemon's log does not show the app's pairing: {served}"
    );
    let writes: Vec<&str> = served
        .lines()
        .filter(|l| l.contains("quiver.desktop") && !l.contains(r#""method":"GET""#))
        .collect();
    assert!(
        writes.is_empty(),
        "the remote daemon was told about the desktop: {writes:?}"
    );

    assert!(
        arrow(&authed, &identity)
            .await
            .1
            .is_none_or(|a| !a.user_installed),
        "the remote daemon filed {identity} as installed"
    );
}

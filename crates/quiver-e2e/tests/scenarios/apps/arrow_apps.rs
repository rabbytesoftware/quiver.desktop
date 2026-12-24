use serde_json::{json, Value};

use crate::support::app::App;
use crate::support::arrow_windows::{
    assert_main_window_has_no_page, open_apps, requests, wait_no_window, wait_open, wait_served,
    wait_window, ARROW_CSP,
};
use crate::support::daemon::Daemon;
use crate::support::env::{required, Env};
use crate::support::events::process_end::end_of;
use crate::support::events::wait::{within, SHORT};
use crate::support::home::Home;
use crate::support::lifecycle::{open_in_app, runtime_of, wait_no_surface, wait_surface};
use crate::support::sandbox::{run_dir, socket_name, tcp_listeners, ui_request};
use crate::support::screen::windows_titled;
use crate::support::upstream::Gate;

#[path = "arrow_apps_chat.rs"]
mod chat;
#[path = "arrow_apps_ended.rs"]
mod ended;

const ECHO: &str = "E2E Echo App";
const SECRETS: [&str; 2] = ["authorization", "cookie"];

fn statics() -> Vec<String> {
    required("QUIVER_E2E_STATIC_NS")
        .split_whitespace()
        .map(String::from)
        .collect()
}

fn static_title(index: usize) -> String {
    format!("E2E Static App {}", index + 1)
}

fn sends(
    exchange: &Value,
    header: &str,
) -> bool {
    let sent = exchange["requestHeaders"].as_array().into_iter().flatten();
    sent.into_iter().any(|sent| sent == header)
}

async fn assert_the_page_was_served_safely(
    app: &mut App,
    namespace: &str,
) {
    wait_served(app, namespace).await;
    let exchanges = requests(app, namespace).await;
    let first = exchanges
        .iter()
        .find(|exchange| exchange["status"] == 200)
        .expect("a served request");
    assert_eq!(first["csp"], ARROW_CSP);
    let content = first["contentType"].as_str().unwrap_or_default();
    assert!(content.starts_with("text/html"), "{first}");
    for exchange in &exchanges {
        assert!(exchange["csp"].is_string(), "no policy: {exchange}");
        for secret in SECRETS {
            assert!(!sends(exchange, secret), "sent {secret}: {exchange}");
        }
    }
}

async fn assert_core_keeps_secrets_from_the_arrow(
    home: &Home,
    identity: &str,
) {
    let (status, body) = ui_request(
        &home.socket(),
        identity,
        "/headers?via=daemon",
        &[
            ("Authorization", "Bearer leaked-token"),
            ("Cookie", "session=leaked"),
            ("X-E2E-Kept", "yes"),
        ],
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let seen: Value = serde_json::from_str(&body).expect("the echo's JSON");
    assert_eq!(seen["headers"]["x-e2e-kept"], "yes");
    assert_eq!(seen["path"], "/headers?via=daemon");
    for secret in SECRETS {
        assert!(seen["headers"][secret].is_null(), "{seen}");
    }
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn a_late_app_gets_its_window_only_once_it_answers_and_is_isolated() {
    let env = Env::load("arrow_apps");
    let echo = required("QUIVER_E2E_ECHO_NS");
    let home = Home::fresh(&env, "arrow_apps_echo");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    let listeners = tcp_listeners();
    let gate = Gate::at(home.root.join("echo.gate"));

    let identity = open_in_app(&mut app, &core, &echo).await;
    let starting = wait_surface(&core, &identity, false).await;
    assert_eq!(
        starting,
        json!({"title": ECHO, "mode": "listen", "path": "/", "ready": false})
    );
    assert_eq!(open_apps(&mut app).await, Vec::<String>::new());
    assert_eq!(windows_titled(ECHO), []);
    app.shot("echo-starting").await;
    let _through = gate.open();

    wait_surface(&core, &identity, true).await;
    wait_open(&mut app, &[&echo]).await;
    wait_window(ECHO).await;
    assert_main_window_has_no_page();
    app.node("screen.arrow").await;
    app.shot("echo-open").await;

    assert_the_page_was_served_safely(&mut app, &echo).await;
    assert_eq!(tcp_listeners(), listeners);
    assert_eq!(run_dir(&home), (0o700, vec![socket_name(&identity)]));
    assert_core_keeps_secrets_from_the_arrow(&home, &identity).await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn every_app_that_is_started_has_a_window_of_its_own() {
    let env = Env::load("arrow_apps");
    let home = Home::fresh(&env, "arrow_apps_many");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());

    let mut apps: Vec<(String, String)> = statics()
        .into_iter()
        .enumerate()
        .map(|(index, namespace)| (namespace, static_title(index)))
        .collect();
    apps.push((required("QUIVER_E2E_ECHO_NS"), ECHO.to_owned()));
    let mut identities = Vec::new();
    for (namespace, title) in &apps {
        let identity = open_in_app(&mut app, &core, namespace).await;
        wait_surface(&core, &identity, true).await;
        wait_window(title).await;
        identities.push(identity);
    }
    let all: Vec<&str> = apps.iter().map(|(arrow, _)| arrow.as_str()).collect();
    wait_open(&mut app, &all).await;
    for ((namespace, title), identity) in apps.iter().zip(&identities) {
        wait_window(title).await;
        wait_served(&mut app, namespace).await;
        assert_eq!(runtime_of(&core, identity).await["state"], "running");
    }
    assert_main_window_has_no_page();
    app.shot("all-open").await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn stop_on_the_page_closes_the_window_and_ends_the_process() {
    let env = Env::load("arrow_apps");
    let (namespace, title) = (statics().remove(0), static_title(0));
    let home = Home::fresh(&env, "arrow_apps_stop");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    let identity = open_in_app(&mut app, &core, &namespace).await;
    wait_surface(&core, &identity, true).await;
    wait_open(&mut app, &[&namespace]).await;
    wait_window(&title).await;
    let pid = runtime_of(&core, &identity).await["active_run"]["pid"]
        .as_u64()
        .and_then(|pid| u32::try_from(pid).ok())
        .expect("the run's pid");

    app.click("arrow.action.stop").await;
    wait_open(&mut app, &[]).await;
    wait_no_window(&title).await;
    wait_no_surface(&core, &identity).await;
    within("the run's process to end", SHORT, end_of(pid)).await;
    let (status, _) = ui_request(&home.socket(), &identity, "/", &[]).await;
    assert_eq!(status, 503);
    app.node("arrow.action.start").await;
    app.shot("after-stop").await;
}

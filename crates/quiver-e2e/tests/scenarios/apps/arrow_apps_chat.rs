use serde_json::json;

use crate::support::app::App;
use crate::support::arrow_windows::{wait_no_window, wait_open, wait_window};
use crate::support::daemon::Daemon;
use crate::support::env::{optional, Env};
use crate::support::home::Home;
use crate::support::lifecycle::{open_in_app, wait_no_surface, wait_surface};
use crate::support::sandbox::{run_dir, socket_name, tcp_listeners, ui_request};

const TITLE: &str = "Quiver Chat";

#[tokio::test]
async fn quiver_chat_runs_sandboxed_in_its_window_and_stops() {
    let Some(env) = Env::load("arrow_apps") else {
        return;
    };
    let manifest =
        optional("QUIVER_E2E_CHAT_MANIFEST").filter(|m| std::path::Path::new(m).is_file());
    let (Some(_), Some(chat)) = (manifest, optional("QUIVER_E2E_CHAT_NS")) else {
        eprintln!("SKIP arrow_apps quiver.chat: no quiver.chat checkout (QUIVER_E2E_CHAT_MANIFEST is not a file); the fixture apps above cover the same claims");
        return;
    };
    let home = Home::fresh(&env, "arrow_apps_chat");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    let listeners = tcp_listeners();
    let identity = open_in_app(&mut app, &core, &chat).await;
    let s = wait_surface(&core, &identity, true).await;
    assert_eq!(
        s,
        json!({"title": TITLE, "mode": "listen", "path": "/", "ready": true})
    );
    assert_eq!(tcp_listeners(), listeners);
    let (mode, sockets) = run_dir(&home);
    assert_eq!((mode, sockets), (0o700, vec![socket_name(&identity)]));
    wait_open(&mut app, &[&chat]).await;
    wait_window(TITLE).await;
    app.click("arrow.action.stop").await;
    wait_open(&mut app, &[]).await;
    wait_no_window(TITLE).await;
    wait_no_surface(&core, &identity).await;
    let (status, _) = ui_request(&home.socket(), &identity, "/", &[]).await;
    assert_eq!(status, 503);
}

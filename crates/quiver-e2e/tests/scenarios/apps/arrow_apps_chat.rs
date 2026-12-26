use serde_json::json;

use crate::support::app::App;
use crate::support::arrow_windows::{wait_no_window, wait_open, wait_window};
use crate::support::daemon::Daemon;
use crate::support::env::{required, Env};
use crate::support::home::Home;
use crate::support::lifecycle::{open_in_app, wait_no_surface, wait_surface};
use crate::support::sandbox::{run_dir, socket_name, tcp_listeners, ui_request};

const ROOM: u16 = 8686;
const TITLE: &str = "Quiver Chat";
const NAME: &str = "rabbytesoftware.quiver-chat";

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn quiver_chat_runs_sandboxed_in_its_window_and_stops() {
    let env = Env::load("arrow_apps");
    let manifest = required("QUIVER_E2E_CHAT_MANIFEST");
    let is_there = std::path::Path::new(&manifest).is_file();
    assert!(is_there, "no checkout of quiver.chat: {manifest}");
    let chat = required("QUIVER_E2E_CHAT_NS");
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
    let opened: Vec<String> = tcp_listeners().difference(&listeners).cloned().collect();
    assert_eq!(opened.len(), 1, "{opened:?}");
    assert!(opened[0].ends_with(&format!(":{ROOM:04X}")), "{opened:?}");
    let (mode, sockets) = run_dir(&home);
    assert_eq!((mode, sockets), (0o700, vec![socket_name(&identity)]));
    wait_open(&mut app, &[&chat]).await;
    wait_window(NAME).await;
    app.click("arrow.action.stop").await;
    wait_open(&mut app, &[]).await;
    wait_no_window(NAME).await;
    wait_no_surface(&core, &identity).await;
    let (status, _) = ui_request(&home.socket(), &identity, "/", &[]).await;
    assert_eq!(status, 503);
    assert_eq!(tcp_listeners(), listeners);
}

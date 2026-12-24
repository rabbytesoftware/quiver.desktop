use serde_json::json;

use crate::support::app::App;
use crate::support::arrow_windows::{wait_no_window, wait_open, wait_window};
use crate::support::arrows::wait_arrow;
use crate::support::daemon::Daemon;
use crate::support::desktop::window_manager::close;
use crate::support::env::{required, Env};
use crate::support::events::process_end::end_of;
use crate::support::events::wait::{within, SHORT};
use crate::support::home::Home;
use crate::support::lifecycle::{open_in_app, start_from_page, wait_surface};
use crate::support::procs::{kill, pgrep};

const ECHO: &str = "E2E Echo App";
const SERVER: [&str; 2] = ["-f", "^python3 ./server.py"];
const CORE: [&str; 2] = ["-f", "quiver[^ ]* daemon"];

struct Open {
    env: Env,
    home: Home,
    app: App,
    core: Daemon,
    namespace: String,
    identity: String,
    server: u32,
}

impl Open {
    async fn echo(name: &str) -> Option<Self> {
        let env = Env::load("arrow_apps_window")?;
        let namespace = required("QUIVER_E2E_ECHO_NS");
        let home = Home::fresh(&env, name);
        let mut app = App::launch(&env, &home).await;
        app.wait_ready().await;
        let core = Daemon::unix(home.socket());
        let identity = open_in_app(&mut app, &core, &namespace).await;
        wait_surface(&core, &identity, true).await;
        wait_window(ECHO).await;
        let servers = pgrep(&SERVER);
        assert_eq!(servers.len(), 1, "{servers:?}");
        Some(Self {
            env,
            home,
            app,
            core,
            namespace,
            identity,
            server: servers[0],
        })
    }

    fn part(
        &self,
        part: &str,
    ) -> String {
        format!("arrow-window.{}.{part}", self.namespace)
    }

    async fn wait_stopped(&mut self) {
        wait_open(&mut self.app, &[]).await;
        wait_no_window(ECHO).await;
        within("its process to end", SHORT, end_of(self.server)).await;
        wait_arrow(&self.core, &self.identity, "stopped", |arrow| {
            arrow.state == "ready"
        })
        .await;
    }
}

#[tokio::test]
async fn the_window_leads_to_the_details_and_its_stop_ends_the_arrow() {
    let Some(mut open) = Open::echo("arrow_window_stop").await else {
        return;
    };
    let window = format!("arrow-window.{}", open.namespace);
    assert_eq!(open.app.node(&window).await.label, ECHO);
    let (state, details, stop) = (open.part("state"), open.part("details"), open.part("stop"));
    open.app
        .matching(json!({"id": state, "label_contains": "Running"}))
        .await;
    open.app.click("sidebar.tab.home").await;
    open.app.gone("screen.arrow").await;
    open.app.click(&details).await;
    open.app.node("screen.arrow").await;
    open.app.node("arrow.action.stop").await;

    open.app.click(&stop).await;
    open.app.gone(&window).await;
    open.wait_stopped().await;
    open.app.node("arrow.action.start").await;
}

#[tokio::test]
async fn closing_the_window_stops_the_arrow() {
    let Some(mut open) = Open::echo("arrow_window_close").await else {
        return;
    };
    close(ECHO);
    open.wait_stopped().await;
    open.app.node("arrow.action.start").await;
}

#[tokio::test]
async fn nothing_is_left_of_an_arrow_whose_core_was_killed() {
    let Some(open) = Open::echo("arrow_window_killed").await else {
        return;
    };
    let cores = pgrep(&CORE);
    assert_eq!(cores.len(), 1, "{cores:?}");
    kill(cores[0]);
    within("Core to end", SHORT, end_of(cores[0])).await;
    open.app.quit().await;

    let mut app = App::launch(&open.env, &open.home).await;
    app.wait_ready().await;
    wait_arrow(&open.core, &open.identity, "at rest", |arrow| {
        arrow.state == "ready"
    })
    .await;
    within("its old process to end", SHORT, end_of(open.server)).await;
    assert_eq!(pgrep(&SERVER), Vec::<u32>::new());
    wait_no_window(ECHO).await;

    start_from_page(&mut app, &open.namespace).await;
    wait_surface(&open.core, &open.identity, true).await;
    wait_window(ECHO).await;
    wait_open(&mut app, &[&open.namespace]).await;
    assert_eq!(pgrep(&SERVER).len(), 1);
    app.shot("started-again").await;
}

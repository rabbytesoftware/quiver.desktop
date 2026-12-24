use crate::support::app::App;
use crate::support::arrow_windows::{wait_no_window, wait_open, wait_window};
use crate::support::arrows::wait_arrow;
use crate::support::daemon::Daemon;
use crate::support::env::{required, Env};
use crate::support::events::process_end::end_of;
use crate::support::events::wait::{within, SHORT};
use crate::support::home::Home;
use crate::support::lifecycle::{open_in_app, wait_surface};
use crate::support::procs::pgrep;

pub const ECHO: &str = "E2E Echo App";
pub const SERVER: [&str; 2] = ["-f", "^python3 ./server.py"];

pub struct OpenEcho {
    pub env: Env,
    pub home: Home,
    pub app: App,
    pub core: Daemon,
    pub namespace: String,
    pub identity: String,
    pub server: u32,
}

impl OpenEcho {
    pub async fn start(name: &str) -> Option<Self> {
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

    pub async fn wait_stopped(&mut self) {
        wait_open(&mut self.app, &[]).await;
        wait_no_window(ECHO).await;
        within("its process to end", SHORT, end_of(self.server)).await;
        wait_arrow(&self.core, &self.identity, "stopped", |arrow| {
            arrow.state == "ready"
        })
        .await;
    }
}

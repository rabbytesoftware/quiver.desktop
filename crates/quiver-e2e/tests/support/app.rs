use std::path::PathBuf;

use quiver_e2e::app::AppProcess;
use quiver_e2e::client::Bridge;
use quiver_e2e::protocol::Node;
use quiver_e2e::seen_state::SeenState;
use serde_json::Value;

use super::desktop::window_manager::close;
use super::env::Env;
use super::home::Home;

const MAIN_TITLE: &str = "Quiver";

/// Generous: a cold daemon boot plus the first frames in software rendering.
pub const WAIT_MS: u64 = 90_000;

pub struct App {
    pub proc: AppProcess,
    pub bridge: Bridge,
    evidence: Option<PathBuf>,
}

impl App {
    /// Starts the app against `home` and connects the bridge.
    pub async fn launch(
        env: &Env,
        home: &Home,
    ) -> Self {
        let proc = AppProcess::launch(&env.app_binary, &home.env())
            .await
            .expect("launch the app");
        let bridge = proc.bridge().await.expect("connect to the bridge");
        Self {
            proc,
            bridge,
            evidence: env.evidence_dir(),
        }
    }

    pub async fn quit(mut self) {
        close(MAIN_TITLE);
        let exit = self.proc.wait_exit().await.expect("the app to exit");
        assert!(exit.success(), "the app ended with {exit}");
    }

    /// The window is up, the daemon answered and the sidebar has settled out of its loading state.
    pub async fn wait_ready(&mut self) {
        self.signal("core.ready").await;
        self.node("sidebar.list").await;
    }

    pub async fn signal(
        &mut self,
        name: &str,
    ) {
        if let Err(e) = self.bridge.wait_signal(name, WAIT_MS).await {
            self.fail(&format!("signal {name}: {e}")).await;
        }
    }

    pub async fn route(
        &mut self,
        path: &str,
    ) {
        self.signal(&format!("route:{path}")).await;
    }

    /// Waits for `id` to be painted and returns it.
    pub async fn node(
        &mut self,
        id: &str,
    ) -> Node {
        match self.bridge.wait_node(id, true, WAIT_MS).await {
            Ok(node) => node,
            Err(e) => self.fail(&format!("node {id}: {e}")).await,
        }
    }

    /// Fails the test with what the app shows right now: every painted id (with its state), the app's state dump
    /// and its last log lines, which is what a timeout needs to be understood.
    pub async fn fail(
        &mut self,
        what: &str,
    ) -> ! {
        self.shot("FAILED").await;
        let (frame, tree) = self
            .bridge
            .tree()
            .await
            .map(|t| (t.frame, t.nodes))
            .unwrap_or_default();
        let ids: Vec<String> = tree
            .iter()
            .map(|n| format!("{} [{}] {:?}", n.id, n.state, n.label))
            .collect();
        let state = self.bridge.state().await.unwrap_or_default();
        let logs = self.bridge.logs(40).await.unwrap_or_default();
        panic!(
            "{what}\npainted (frame {frame}):\n  {}\nstate: {state}\nwindows:\n{}\nlast logs:\n  {}",
            ids.join("\n  "),
            x_windows(),
            logs.join("\n  ")
        );
    }

    /// Waits for a node by filter (`id` or `prefix`, `label_contains`, `state_contains`) and returns it.
    pub async fn matching(
        &mut self,
        filter: serde_json::Value,
    ) -> Node {
        match self
            .bridge
            .wait_matching(filter.clone(), true, WAIT_MS)
            .await
        {
            Ok(node) => node,
            Err(e) => self.fail(&format!("node {filter}: {e}")).await,
        }
    }

    /// Waits until no node matches the filter (a state that wears off: `lifted`, `focused`).
    pub async fn gone_matching(
        &mut self,
        filter: serde_json::Value,
    ) {
        if let Err(e) = self
            .bridge
            .wait_matching(filter.clone(), false, WAIT_MS)
            .await
        {
            self.fail(&format!("node {filter} never went away: {e}"))
                .await;
        }
    }

    pub async fn until_state(
        &mut self,
        what: &str,
        holds: impl Fn(&Value) -> bool,
    ) -> Value {
        let mut seen = SeenState::default();
        loop {
            let newer = self.bridge.wait_state(seen.revision, WAIT_MS).await;
            seen = match newer {
                Ok(newer) => newer,
                Err(e) => {
                    self.fail(&format!("{what}: {e}; last {}", seen.state))
                        .await
                }
            };
            if holds(&seen.state) {
                return seen.state;
            }
        }
    }

    pub async fn gone(
        &mut self,
        id: &str,
    ) {
        if let Err(e) = self.bridge.wait_node(id, false, WAIT_MS).await {
            self.fail(&format!("{id} never went away: {e}")).await;
        }
    }

    pub async fn find(
        &mut self,
        id: &str,
    ) -> Option<Node> {
        self.bridge.find(id).await.expect("ui.find")
    }

    pub async fn click(
        &mut self,
        id: &str,
    ) {
        // Enabled, not just painted: a button waits on form state that follows the typing by a frame.
        self.matching(serde_json::json!({"id": id, "enabled": true}))
            .await;
        if let Err(e) = self.bridge.click(id).await {
            self.fail(&format!("click {id}: {e}")).await;
        }
    }

    /// Every painted element whose id starts with `prefix`.
    pub async fn with_prefix(
        &mut self,
        prefix: &str,
    ) -> Vec<Node> {
        self.bridge
            .tree()
            .await
            .expect("ui.tree")
            .nodes
            .into_iter()
            .filter(|n| n.id.starts_with(prefix))
            .collect()
    }

    /// Clicks the field `id`, waits until it reports `[focused]` (the click is an OS event the app handles
    /// asynchronously: typing before it landed would go nowhere) and types `text`.
    pub async fn type_into(
        &mut self,
        id: &str,
        text: &str,
    ) {
        self.click(id).await;
        self.matching(serde_json::json!({"id": id, "state_contains": "[focused]"}))
            .await;
        if let Err(e) = self.bridge.type_text(None, text).await {
            self.fail(&format!("type into {id}: {e}")).await;
        }
    }

    pub async fn enter_text(
        &mut self,
        id: &str,
        text: &str,
    ) {
        self.type_into(id, text).await;
        self.bridge.os_key("Return").await.expect("press Return");
    }

    pub async fn shot(
        &mut self,
        name: &str,
    ) {
        let Some(dir) = &self.evidence else { return };
        if let Ok(png) = self.bridge.screenshot_png().await {
            let _ = std::fs::write(dir.join(format!("{name}.png")), png);
        }
    }
}

/// The X server's window tree and the window manager processes, for a timeout that looks like "the window never
/// showed" (an unmapped window is never redrawn, so its tree stops changing).
fn x_windows() -> String {
    let run = |program: &str, args: &[&str]| {
        std::process::Command::new(program)
            .args(args)
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_else(|e| format!("{program}: {e}"))
    };
    format!(
        "{}{}",
        run("pgrep", &["-a", "openbox"]),
        run("xwininfo", &["-root", "-tree"])
    )
}

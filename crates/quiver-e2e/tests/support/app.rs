use std::path::PathBuf;

use quiver_e2e::app::AppProcess;
use quiver_e2e::client::Bridge;
use quiver_e2e::protocol::Node;
use quiver_e2e::seen_state::SeenState;
use serde_json::Value;

use super::desktop::window_manager::close;
use super::env::Env;
use super::events::wait::{within, LONG};
use super::home::Home;

const MAIN_TITLE: &str = "Quiver";
const ONE_NOTCH: f32 = 40.0;

pub const WAIT_MS: u64 = 90_000;

pub struct App {
    pub proc: AppProcess,
    pub bridge: Bridge,
    evidence: Option<PathBuf>,
}

impl App {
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
        let exit = within("Quiver to close", LONG, self.proc.wait_exit()).await;
        let exit = exit.expect("the app to exit");
        assert!(exit.success(), "the app ended with {exit}");
    }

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

    pub async fn node(
        &mut self,
        id: &str,
    ) -> Node {
        match self.bridge.wait_node(id, WAIT_MS).await {
            Ok(node) => node,
            Err(e) => self.fail(&format!("node {id}: {e}")).await,
        }
    }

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

    pub async fn matching(
        &mut self,
        filter: serde_json::Value,
    ) -> Node {
        match self.bridge.wait_matching(filter.clone(), WAIT_MS).await {
            Ok(node) => node,
            Err(e) => self.fail(&format!("node {filter}: {e}")).await,
        }
    }

    pub async fn gone_matching(
        &mut self,
        filter: serde_json::Value,
    ) {
        if let Err(e) = self
            .bridge
            .wait_none_matching(filter.clone(), WAIT_MS)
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
        match tokio::time::timeout(LONG, self.state_that(holds)).await {
            Ok(Ok(state)) => state,
            Ok(Err(e)) => self.fail(&format!("{what}: {e}")).await,
            Err(_) => self.fail(&format!("{what}: it never came")).await,
        }
    }

    async fn state_that(
        &mut self,
        holds: impl Fn(&Value) -> bool,
    ) -> quiver_e2e::Result<Value> {
        let mut seen = SeenState::default();
        loop {
            seen = self.bridge.wait_state(seen.revision, WAIT_MS).await?;
            if holds(&seen.state) {
                return Ok(seen.state);
            }
        }
    }

    pub async fn gone(
        &mut self,
        id: &str,
    ) {
        if let Err(e) = self.bridge.wait_gone(id, WAIT_MS).await {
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
        self.matching(serde_json::json!({"id": id, "enabled": true}))
            .await;
        if let Err(e) = self.bridge.click(id).await {
            self.fail(&format!("click {id}: {e}")).await;
        }
    }

    pub async fn hover(
        &mut self,
        id: &str,
    ) {
        self.matching(serde_json::json!({"id": id, "enabled": true}))
            .await;
        if let Err(e) = self.bridge.hover(id).await {
            self.fail(&format!("point at {id}: {e}")).await;
        }
    }

    pub async fn scroll_to(
        &mut self,
        id: &str,
        screen: &str,
    ) {
        loop {
            let (node, page) = (self.node(id).await, self.node(screen).await);
            let Some(notch) = notch_towards(&node, &page) else {
                return;
            };
            if let Err(e) = self.bridge.scroll(screen, 0.0, notch).await {
                self.fail(&format!("scroll {screen} to {id}: {e}")).await;
            }
            self.matching(moved_by(&node, notch)).await;
        }
    }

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

    pub async fn resize(
        &mut self,
        (width, height): (u32, u32),
    ) {
        let size = serde_json::json!({"width": width, "height": height});
        let resized = self.bridge.call("window.resize", size).await;
        resized.expect("resize the window");
    }

    pub async fn type_into(
        &mut self,
        id: &str,
        text: &str,
    ) {
        self.matching(serde_json::json!({"id": id, "enabled": true}))
            .await;
        if let Err(e) = self.bridge.type_text(Some(id), text).await {
            self.fail(&format!("type into {id}: {e}")).await;
        }
    }

    pub async fn enter_text(
        &mut self,
        id: &str,
        text: &str,
    ) {
        self.type_into(id, text).await;
        self.bridge.key("enter").await.expect("press Enter");
    }

    pub async fn shot(
        &mut self,
        name: &str,
    ) {
        let Some(dir) = &self.evidence else { return };
        if let Ok(png) = self.bridge.screenshot_png().await {
            std::fs::write(dir.join(format!("{name}.png")), png).expect("keep the picture");
        }
    }
}

fn notch_towards(
    node: &Node,
    page: &Node,
) -> Option<f32> {
    if node.y < page.y {
        return Some(-ONE_NOTCH);
    }
    (node.y + node.h > page.y + page.h).then_some(ONE_NOTCH)
}

fn moved_by(
    node: &Node,
    notch: f32,
) -> Value {
    let side = if notch > 0.0 { "y_lt" } else { "y_gt" };
    serde_json::json!({"id": node.id, side: node.y})
}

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

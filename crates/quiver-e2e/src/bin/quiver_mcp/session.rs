use std::path::Path;

use anyhow::{anyhow, Context, Result};
use quiver_e2e::app::AppProcess;
use quiver_e2e::client::Bridge;
use quiver_e2e::protocol::Node;
use serde_json::Value;

use crate::answers::{error, picture, pretty, text};
use crate::arguments::Arguments;

const WAIT_MS: u64 = 30_000;
const LOG_LINES: u64 = 100;

#[derive(Default)]
pub struct Session {
    app: Option<AppProcess>,
    bridge: Option<Bridge>,
}

impl Session {
    pub async fn call(
        &mut self,
        params: &Value,
    ) -> Value {
        let name = params["name"].as_str().unwrap_or_default();
        let args = Arguments(&params["arguments"]);
        let answer = match name {
            "app_launch" => self.launch(&args).await,
            "app_stop" => self.stop().await,
            _ => self.drive(name, &args).await,
        };
        answer.unwrap_or_else(|e| error(e.to_string()))
    }

    async fn launch(
        &mut self,
        args: &Arguments<'_>,
    ) -> Result<Value> {
        let binary = Path::new(args.text("binary"));
        let app = AppProcess::launch(binary, &args.pairs("env")).await?;
        self.bridge = Some(app.bridge().await?);
        let port = app.port();
        self.app = Some(app);
        Ok(text(format!("launched; bridge on port {port}")))
    }

    async fn stop(&mut self) -> Result<Value> {
        if let Some(mut app) = self.app.take() {
            app.kill().await?;
        }
        self.bridge = None;
        Ok(text("stopped"))
    }

    async fn drive(
        &mut self,
        name: &str,
        args: &Arguments<'_>,
    ) -> Result<Value> {
        let bridge = self
            .bridge
            .as_mut()
            .context("no app launched; call app_launch first")?;
        match name {
            "ui_tree" => pretty(&bridge.tree().await?),
            "ui_find" => pretty(&bridge.find(args.text("id")).await?),
            "state_dump" => pretty(&bridge.state().await?),
            "logs" => {
                let count = args.count_or("n", LOG_LINES);
                Ok(text(bridge.logs(count as usize).await?.join("\n")))
            }
            "screenshot" => Ok(picture(&bridge.screenshot_png().await?)),
            "wait_node" => {
                let node = wait_for_node(bridge, args).await?;
                Ok(text(serde_json::to_string(&node)?))
            }
            _ => act(bridge, name, args).await.map(text),
        }
    }
}

async fn wait_for_node(
    bridge: &mut Bridge,
    args: &Arguments<'_>,
) -> Result<Node> {
    let (id, limit) = (args.text("id"), args.count_or("timeout_ms", WAIT_MS));
    if args.is_yes_unless_said("present") {
        return Ok(bridge.wait_node(id, limit).await?);
    }
    bridge.wait_gone(id, limit).await?;
    Ok(Node {
        id: id.to_string(),
        ..Node::default()
    })
}

async fn act(
    bridge: &mut Bridge,
    name: &str,
    args: &Arguments<'_>,
) -> Result<&'static str> {
    match name {
        "ui_click" => {
            bridge.click(args.text("id")).await?;
            Ok("clicked")
        }
        "ui_type" => {
            let id = args.optional_text("id");
            bridge.type_text(id, args.text("text")).await?;
            Ok("typed")
        }
        "ui_key" => {
            bridge.key(args.text("keys")).await?;
            Ok("pressed")
        }
        "ui_scroll" => {
            let (dx, dy) = (args.distance("dx"), args.distance("dy"));
            bridge.scroll(args.text("id"), dx, dy).await?;
            Ok("scrolled")
        }
        "wait_signal" => {
            let limit = args.count_or("timeout_ms", WAIT_MS);
            bridge.wait_signal(args.text("signal"), limit).await?;
            Ok("signal received")
        }
        other => Err(anyhow!("unknown tool {other}")),
    }
}

mod bridge_handles;
mod driver;
mod node_filter;

use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

use crate::protocol::{Node, Ping, Request, Response, PORT_LINE_PREFIX};
use crate::seen_state::SeenState;
use crate::{Error, Result};
use node_filter::NodeFilter;

pub use bridge_handles::BridgeHandles;
pub use driver::Driver;

type RpcResult = std::result::Result<Value, (i64, String)>;

pub async fn serve<D: Driver>(
    port: u16,
    driver: Arc<D>,
    handles: BridgeHandles,
) -> Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", port)).await?;
    let bound = listener.local_addr()?.port();
    println!("{PORT_LINE_PREFIX}{bound}");
    loop {
        let (stream, _) = listener.accept().await?;
        tokio::spawn(connection(stream, driver.clone(), handles.clone()));
    }
}

async fn connection<D: Driver>(
    stream: TcpStream,
    driver: Arc<D>,
    handles: BridgeHandles,
) {
    let (read, mut write) = stream.into_split();
    let mut lines = BufReader::new(read).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        let resp = match serde_json::from_str::<Request>(&line) {
            Ok(req) => {
                let id = req.id;
                match dispatch(&*driver, &handles, &req.method, req.params).await {
                    Ok(v) => Response::ok(id, v),
                    Err((code, msg)) => Response::err(id, code, msg),
                }
            }
            Err(e) => Response::err(0, -32700, e.to_string()),
        };
        let Ok(mut bytes) = serde_json::to_vec(&resp) else {
            continue;
        };
        bytes.push(b'\n');
        if write.write_all(&bytes).await.is_err() {
            break;
        }
    }
}

fn app_err(e: String) -> (i64, String) {
    (-32000, e)
}

async fn dispatch<D: Driver>(
    d: &D,
    h: &BridgeHandles,
    method: &str,
    p: Value,
) -> RpcResult {
    let id = p["id"].as_str().unwrap_or_default();
    let timeout = Duration::from_millis(p["timeout_ms"].as_u64().unwrap_or(30_000));
    match method {
        "app.ping" => Ok(json!(Ping {
            version: env!("CARGO_PKG_VERSION").into(),
            pid: std::process::id(),
            frame: *h.frames.borrow()
        })),
        "ui.tree" => Ok(json!(d.tree().await)),
        "ui.find" => Ok(json!(d.tree().await.nodes.into_iter().find(|n| n.id == id))),
        "ui.click" => d.click(id, false).await.map(|_| json!({})).map_err(app_err),
        "ui.double_click" => d.click(id, true).await.map(|_| json!({})).map_err(app_err),
        "ui.hover" => d.hover(id).await.map(|_| json!({})).map_err(app_err),
        "ui.right_click" => d.right_click(id).await.map(|_| json!({})).map_err(app_err),
        "os.key" => d
            .os_key(p["keys"].as_str().unwrap_or_default())
            .await
            .map(|_| json!({}))
            .map_err(app_err),
        "ui.type" => d
            .type_text(p["id"].as_str(), p["text"].as_str().unwrap_or_default())
            .await
            .map(|_| json!({}))
            .map_err(app_err),
        "ui.key" => d
            .key(p["keys"].as_str().unwrap_or_default())
            .await
            .map(|_| json!({}))
            .map_err(app_err),
        "ui.scroll" => d
            .scroll(
                id,
                p["dx"].as_f64().unwrap_or(0.0) as f32,
                p["dy"].as_f64().unwrap_or(0.0) as f32,
            )
            .await
            .map(|_| json!({}))
            .map_err(app_err),
        "wait.signal" => {
            let name = p["signal"].as_str().unwrap_or_default();
            tokio::time::timeout(timeout, h.signals.wait(name))
                .await
                .map(|_| json!({}))
                .map_err(|_| (-32001, format!("timed out waiting for signal {name}")))
        }
        "wait.node" => {
            let present = p["present"].as_bool().unwrap_or(true);
            tokio::time::timeout(timeout, wait_node(d, h, &p, present))
                .await
                .map_err(|_| {
                    (
                        -32001,
                        format!("timed out waiting for node {id} present={present}"),
                    )
                })
        }
        "state.dump" => Ok(d.state().await),
        "wait.state" => {
            let after = p["after"].as_u64().unwrap_or_default();
            tokio::time::timeout(timeout, state_after(d, h, after))
                .await
                .map(|seen| json!(seen))
                .map_err(|_| (-32001, format!("no other state than {after} came")))
        }
        "logs.recent" => Ok(json!(d.logs(p["n"].as_u64().unwrap_or(100) as usize).await)),
        "window.screenshot" => {
            use base64::Engine as _;
            let png = d.screenshot_png().await.map_err(app_err)?;
            Ok(json!({ "png_base64": base64::engine::general_purpose::STANDARD.encode(png) }))
        }
        "window.resize" => d
            .resize(
                p["width"].as_f64().unwrap_or(1200.0) as f32,
                p["height"].as_f64().unwrap_or(800.0) as f32,
            )
            .await
            .map(|_| json!({}))
            .map_err(app_err),
        other => Err((-32601, format!("unknown method {other}"))),
    }
}

async fn wait_node<D: Driver>(
    d: &D,
    h: &BridgeHandles,
    params: &Value,
    present: bool,
) -> Value {
    let filter = NodeFilter::from_params(params);
    let mut frames = h.frames.subscribe();
    loop {
        let found: Option<Node> = d.tree().await.nodes.into_iter().find(|n| filter.matches(n));
        if found.is_some() == present {
            return json!(found);
        }
        if frames.changed().await.is_err() {
            return json!(null);
        }
    }
}

async fn state_after<D: Driver>(
    driver: &D,
    handles: &BridgeHandles,
    after: u64,
) -> SeenState {
    let mut revisions = handles.states.subscribe();
    let newer = revisions.wait_for(|revision| *revision > after).await;
    let revision = newer.map_or(after, |revision| *revision);
    let state = driver.state().await;
    SeenState { revision, state }
}

impl From<Error> for std::io::Error {
    fn from(e: Error) -> Self {
        std::io::Error::other(e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use async_trait::async_trait;

    use super::*;
    use crate::client::Bridge;
    use crate::protocol::Tree;

    struct Fake;

    #[async_trait]
    impl Driver for Fake {
        async fn tree(&self) -> Tree {
            Tree {
                frame: 1,
                nodes: vec![Node {
                    id: "ok".into(),
                    kind: "button".into(),
                    label: "OK".into(),
                    enabled: true,
                    state: String::new(),
                    x: 1.0,
                    y: 2.0,
                    w: 3.0,
                    h: 4.0,
                }],
            }
        }
        async fn click(
            &self,
            id: &str,
            _d: bool,
        ) -> std::result::Result<(), String> {
            if id == "ok" {
                Ok(())
            } else {
                Err(format!("no element {id}"))
            }
        }
        async fn hover(
            &self,
            _: &str,
        ) -> std::result::Result<(), String> {
            Ok(())
        }
        async fn type_text(
            &self,
            _: Option<&str>,
            _: &str,
        ) -> std::result::Result<(), String> {
            Ok(())
        }
        async fn key(
            &self,
            _: &str,
        ) -> std::result::Result<(), String> {
            Ok(())
        }
        async fn scroll(
            &self,
            _: &str,
            _: f32,
            _: f32,
        ) -> std::result::Result<(), String> {
            Ok(())
        }
        async fn state(&self) -> Value {
            json!({"screen": "home"})
        }
        async fn logs(
            &self,
            _: usize,
        ) -> Vec<String> {
            vec!["hello".into()]
        }
        async fn screenshot_png(&self) -> std::result::Result<Vec<u8>, String> {
            Ok(vec![1, 2, 3])
        }
        async fn resize(
            &self,
            _: f32,
            _: f32,
        ) -> std::result::Result<(), String> {
            Ok(())
        }
    }

    async fn start() -> (Bridge, BridgeHandles) {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let handles = BridgeHandles::new();
        let (driver, h) = (Arc::new(Fake), handles.clone());
        tokio::spawn(async move {
            loop {
                let (s, _) = listener.accept().await.unwrap();
                tokio::spawn(connection(s, driver.clone(), h.clone()));
            }
        });
        (Bridge::connect(port).await.unwrap(), handles)
    }

    #[tokio::test]
    async fn tree_find_click_and_errors_round_trip() {
        let (mut b, _) = start().await;
        assert_eq!(b.tree().await.unwrap().nodes.len(), 1);
        assert!(b.find("ok").await.unwrap().is_some());
        assert!(b.find("missing").await.unwrap().is_none());
        b.click("ok").await.unwrap();
        assert!(matches!(
            b.click("missing").await,
            Err(Error::Rpc { code: -32000, .. })
        ));
        assert_eq!(b.state().await.unwrap()["screen"], "home");
        assert_eq!(b.screenshot_png().await.unwrap(), vec![1, 2, 3]);
    }

    #[tokio::test]
    async fn a_state_is_seen_once_and_then_only_when_it_changes() {
        let (mut b, h) = start().await;
        let first = b.wait_state(0, 5_000).await.unwrap();
        assert_eq!(first.state["screen"], "home");
        let same = b.wait_state(first.revision, 50).await;
        assert!(matches!(same, Err(Error::Rpc { code: -32001, .. })));
        h.states.send_modify(|revision| *revision += 1);
        let next = b.wait_state(first.revision, 5_000).await.unwrap();
        assert!(next.revision > first.revision);
    }

    #[tokio::test]
    async fn wait_signal_returns_when_the_app_raises_it() {
        let (mut b, h) = start().await;
        h.signals.raise("core.ready");
        b.wait_signal("core.ready", 5_000).await.unwrap();
    }

    #[tokio::test]
    async fn wait_signal_times_out_on_a_signal_that_never_fires() {
        let (mut b, _) = start().await;
        assert!(matches!(
            b.wait_signal("never", 50).await,
            Err(Error::Rpc { code: -32001, .. })
        ));
    }

    #[tokio::test]
    async fn wait_node_absent_resolves_for_a_missing_node() {
        let (mut b, _) = start().await;
        b.wait_node("missing", false, 5_000).await.unwrap();
    }
}

use std::future::Future;
use std::time::Duration;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde_json::{json, Value};
use tokio::time::timeout;

use super::node_filter::NodeFilter;
use super::{BridgeHandles, Driver};
use crate::protocol::{Node, Ping};
use crate::seen_state::SeenState;

const APP_FAILED: i64 = -32000;
const TIMED_OUT: i64 = -32001;
const UNKNOWN_METHOD: i64 = -32601;
const PATIENCE_MS: u64 = 30_000;
const LINES_OF_THE_LOG: u64 = 100;
const WIDTH: f64 = 1200.0;
const HEIGHT: f64 = 800.0;

type RpcResult = Result<Value, (i64, String)>;

pub(super) async fn dispatch<D: Driver>(
    driver: &D,
    handles: &BridgeHandles,
    method: &str,
    params: Value,
) -> RpcResult {
    let text = |key: &str| params[key].as_str().unwrap_or_default();
    let number = |key: &str, usual: f64| params[key].as_f64().unwrap_or(usual) as f32;
    let id = text("id");
    match method {
        "app.ping" => Ok(ping(handles)),
        "ui.tree" => Ok(json!(driver.tree().await)),
        "ui.find" => Ok(json!(find(driver, |node| node.id == id).await)),
        "ui.click" => done(driver.click(id).await),
        "ui.double_click" => done(driver.double_click(id).await),
        "ui.hover" => done(driver.hover(id).await),
        "ui.right_click" => done(driver.right_click(id).await),
        "ui.type" => done(driver.type_text(params["id"].as_str(), text("text")).await),
        "ui.key" => done(driver.key(text("keys")).await),
        "ui.scroll" => {
            let (dx, dy) = (number("dx", 0.0), number("dy", 0.0));
            done(driver.scroll(id, dx, dy).await)
        }
        "os.key" => done(driver.os_key(text("keys")).await),
        "wait.signal" => wait_signal(handles, &params).await,
        "wait.node" => wait_node(driver, handles, &params).await,
        "wait.state" => wait_state(driver, handles, &params).await,
        "state.dump" => Ok(driver.state().await),
        "logs.recent" => {
            let lines = params["n"].as_u64().unwrap_or(LINES_OF_THE_LOG);
            Ok(json!(driver.logs(lines as usize).await))
        }
        "window.screenshot" => screenshot(driver).await,
        "window.resize" => {
            let (width, height) = (number("width", WIDTH), number("height", HEIGHT));
            done(driver.resize(width, height).await)
        }
        other => Err((UNKNOWN_METHOD, format!("unknown method {other}"))),
    }
}

fn ping(handles: &BridgeHandles) -> Value {
    json!(Ping {
        version: env!("CARGO_PKG_VERSION").into(),
        pid: std::process::id(),
        frame: *handles.frames.borrow(),
    })
}

fn done(result: Result<(), String>) -> RpcResult {
    match result {
        Ok(()) => Ok(json!({})),
        Err(why) => Err((APP_FAILED, why)),
    }
}

async fn find<D: Driver>(
    driver: &D,
    is_wanted: impl Fn(&Node) -> bool,
) -> Option<Node> {
    driver.tree().await.nodes.into_iter().find(is_wanted)
}

async fn screenshot<D: Driver>(driver: &D) -> RpcResult {
    let png = driver.screenshot_png().await;
    let png = png.map_err(|why| (APP_FAILED, why))?;
    Ok(json!({ "png_base64": STANDARD.encode(png) }))
}

async fn in_time<T>(
    params: &Value,
    waiting: impl Future<Output = T>,
    when_late: String,
) -> Result<T, (i64, String)> {
    let limit = Duration::from_millis(params["timeout_ms"].as_u64().unwrap_or(PATIENCE_MS));
    let ended = timeout(limit, waiting).await;
    ended.map_err(|_| (TIMED_OUT, when_late))
}

async fn wait_signal(
    handles: &BridgeHandles,
    params: &Value,
) -> RpcResult {
    let name = params["signal"].as_str().unwrap_or_default();
    let when_late = format!("timed out waiting for signal {name}");
    in_time(params, handles.signals.wait(name), when_late).await?;
    Ok(json!({}))
}

async fn wait_node<D: Driver>(
    driver: &D,
    handles: &BridgeHandles,
    params: &Value,
) -> RpcResult {
    let id = params["id"].as_str().unwrap_or_default();
    let present = params["present"].as_bool().unwrap_or(true);
    let when_late = format!("timed out waiting for node {id} present={present}");
    let filter = NodeFilter::from_params(params);
    let mut frames = handles.frames.subscribe();
    let waiting = async {
        loop {
            let found = find(driver, |node| filter.matches(node)).await;
            if found.is_some() == present || frames.changed().await.is_err() {
                return found.filter(|_| present);
            }
        }
    };
    let found = in_time(params, waiting, when_late).await?;
    Ok(json!(found))
}

async fn wait_state<D: Driver>(
    driver: &D,
    handles: &BridgeHandles,
    params: &Value,
) -> RpcResult {
    let after = params["after"].as_u64().unwrap_or_default();
    let when_late = format!("no other state than {after} came");
    let seen = in_time(params, state_after(driver, handles, after), when_late).await?;
    Ok(json!(seen))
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

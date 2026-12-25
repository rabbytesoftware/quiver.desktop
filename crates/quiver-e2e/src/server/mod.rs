mod bridge_handles;
mod dispatch;
mod driver;
mod node_filter;

use std::sync::Arc;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

use crate::protocol::{Request, Response, PORT_LINE_PREFIX};
use crate::{Error, Result};
use dispatch::dispatch;

pub use bridge_handles::BridgeHandles;
pub use driver::Driver;

const NOT_JSON: i64 = -32700;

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
        let answer = answer_to(&line, &*driver, &handles).await;
        let Ok(mut bytes) = serde_json::to_vec(&answer) else {
            continue;
        };
        bytes.push(b'\n');
        if write.write_all(&bytes).await.is_err() {
            break;
        }
    }
}

async fn answer_to<D: Driver>(
    line: &str,
    driver: &D,
    handles: &BridgeHandles,
) -> Response {
    let asked = match serde_json::from_str::<Request>(line) {
        Ok(asked) => asked,
        Err(error) => return Response::err(0, NOT_JSON, error.to_string()),
    };
    match dispatch(driver, handles, &asked.method, asked.params).await {
        Ok(result) => Response::ok(asked.id, result),
        Err((code, message)) => Response::err(asked.id, code, message),
    }
}

impl From<Error> for std::io::Error {
    fn from(e: Error) -> Self {
        std::io::Error::other(e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use async_trait::async_trait;
    use serde_json::{json, Value};

    use super::*;
    use crate::client::Bridge;
    use crate::protocol::{Node, Tree};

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
        ) -> std::result::Result<(), String> {
            if id != "ok" {
                return Err(format!("no element {id}"));
            }
            Ok(())
        }
        async fn double_click(
            &self,
            id: &str,
        ) -> std::result::Result<(), String> {
            self.click(id).await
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
        b.wait_gone("missing", 5_000).await.unwrap();
    }
}

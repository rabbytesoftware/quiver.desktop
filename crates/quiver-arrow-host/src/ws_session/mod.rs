mod from_page;
mod relaying;
mod socket;
mod to_socket;

use std::collections::HashMap;
use std::sync::Arc;

use serde_json::json;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

use crate::hosts::ArrowHosts;
use crate::upstream::ArrowUpstream;
use crate::ws::ws_target;
use from_page::FromPage;
use relaying::Relaying;
use socket::Socket;
use to_socket::ToSocket;

pub struct WsSession {
    host: String,
    hosts: Arc<ArrowHosts>,
    upstream: Arc<dyn ArrowUpstream>,
    out: UnboundedSender<String>,
    sockets: HashMap<String, Socket>,
}

fn to_page(
    kind: &str,
    id: &str,
    extra: serde_json::Value,
) -> String {
    let mut message = json!({"__arrowShim": 1, "type": kind, "id": id});
    if let (Some(base), Some(more)) = (message.as_object_mut(), extra.as_object()) {
        base.extend(more.clone());
    }
    message.to_string()
}

impl WsSession {
    pub fn new(
        host: String,
        hosts: Arc<ArrowHosts>,
        upstream: Arc<dyn ArrowUpstream>,
        out: UnboundedSender<String>,
    ) -> Self {
        Self {
            host,
            hosts,
            upstream,
            out,
            sockets: HashMap::new(),
        }
    }

    pub fn handle(
        &mut self,
        body: &str,
    ) {
        let Ok(message) = serde_json::from_str::<FromPage>(body) else {
            return;
        };
        match message {
            FromPage::Hello => self.sockets.clear(),
            FromPage::Open { id, path } => self.open(id, &path),
            FromPage::Send { id, data } => {
                if let Some(socket) = self.sockets.get(&id) {
                    let _ = socket.commands.send(ToSocket::Send(data));
                }
            }
            FromPage::Close { id } => {
                if let Some(socket) = self.sockets.get(&id) {
                    let _ = socket.commands.send(ToSocket::Close);
                }
            }
        }
    }

    fn open(
        &mut self,
        id: String,
        path: &str,
    ) {
        let Ok(target) = ws_target(&self.hosts, &self.host, path) else {
            let _ = self.out.send(to_page("ws-error", &id, json!({})));
            let _ = self
                .out
                .send(to_page("ws-close", &id, json!({"code": 1008})));
            return;
        };
        let (commands, inbox) = unbounded_channel();
        let task = tokio::spawn(run_socket(
            self.upstream.clone(),
            target,
            id.clone(),
            inbox,
            self.out.clone(),
        ));
        self.sockets.insert(id, Socket { commands, task });
    }
}

async fn run_socket(
    upstream: Arc<dyn ArrowUpstream>,
    target: String,
    id: String,
    inbox: UnboundedReceiver<ToSocket>,
    out: UnboundedSender<String>,
) {
    match upstream.open_ws(&target).await {
        Ok(relay) => Relaying { id, relay, out }.run(inbox).await,
        Err(error) => {
            let path = target.split('?').next().unwrap_or_default();
            log::debug!("arrow websocket {path}: {error}");
            let _ = out.send(to_page("ws-error", &id, json!({})));
            let _ = out.send(to_page("ws-close", &id, json!({"code": 1006})));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use tokio::sync::Notify;

    use super::*;
    use crate::message::{ArrowRequest, ArrowResponse};
    use crate::upstream::WsRelay;
    use crate::{Error, Result};
    use async_trait::async_trait;

    #[derive(Default)]
    struct Echo {
        opened: Mutex<Vec<String>>,
        one_is_gone: Arc<Notify>,
    }

    struct EchoSocket {
        is_gone: Arc<Notify>,
        queue: std::collections::VecDeque<String>,
        wake: Option<Notify>,
    }

    impl Drop for EchoSocket {
        fn drop(&mut self) {
            self.is_gone.notify_one();
        }
    }

    #[async_trait]
    impl WsRelay for EchoSocket {
        async fn send(
            &mut self,
            text: String,
        ) -> Result<()> {
            self.queue.push_back(text);
            if let Some(wake) = &self.wake {
                wake.notify_one();
            }
            Ok(())
        }
        async fn recv(&mut self) -> Option<String> {
            loop {
                if let Some(text) = self.queue.pop_front() {
                    return Some(text);
                }
                self.wake.as_ref()?.notified().await;
            }
        }
        async fn close(&mut self) {}
    }

    #[async_trait]
    impl ArrowUpstream for Echo {
        async fn request(
            &self,
            _: ArrowRequest,
        ) -> Result<ArrowResponse> {
            Err(Error::Upstream("not used".into()))
        }
        async fn open_ws(
            &self,
            path: &str,
        ) -> Result<Box<dyn WsRelay>> {
            if path.contains("refused") {
                return Err(Error::Upstream("refused".into()));
            }
            self.opened.lock().unwrap().push(path.to_owned());
            Ok(Box::new(EchoSocket {
                is_gone: Arc::clone(&self.one_is_gone),
                queue: Default::default(),
                wake: Some(Notify::new()),
            }))
        }
    }

    fn session() -> (WsSession, UnboundedReceiver<String>, Arc<Echo>, String) {
        let hosts = Arc::new(ArrowHosts::new());
        let host = hosts.register("local", "github.com/user/chat");
        let upstream = Arc::new(Echo::default());
        let (out, rx) = unbounded_channel();
        let session = WsSession::new(host.clone(), hosts, upstream.clone(), out);
        (session, rx, upstream, host)
    }

    async fn next(rx: &mut UnboundedReceiver<String>) -> serde_json::Value {
        let line = rx.recv().await.expect("a message for the page");
        serde_json::from_str(&line).unwrap()
    }

    #[tokio::test]
    async fn a_socket_opens_on_the_arrows_own_path_and_frames_go_both_ways() {
        let (mut s, mut rx, upstream, _) = session();
        s.handle(r#"{"__arrowShim":1,"type":"ws-open","id":"a-1","path":"/ws?u=bob"}"#);
        let opened = next(&mut rx).await;
        assert_eq!(
            (opened["type"].as_str(), opened["id"].as_str()),
            (Some("ws-open"), Some("a-1"))
        );
        assert_eq!(
            upstream.opened.lock().unwrap().as_slice(),
            ["/v0/ui/github.com%2Fuser%2Fchat/ws?u=bob"]
        );

        s.handle(r#"{"type":"ws-send","id":"a-1","data":"hi"}"#);
        let echoed = next(&mut rx).await;
        assert_eq!(
            (echoed["type"].as_str(), echoed["data"].as_str()),
            (Some("ws-message"), Some("hi"))
        );

        s.handle(r#"{"type":"ws-close","id":"a-1"}"#);
        let closed = next(&mut rx).await;
        assert_eq!(
            (closed["type"].as_str(), closed["code"].as_u64()),
            (Some("ws-close"), Some(1000))
        );
    }

    #[tokio::test]
    async fn an_unsafe_path_never_reaches_the_daemon() {
        let (mut s, mut rx, upstream, _) = session();
        s.handle(r#"{"type":"ws-open","id":"x","path":"/../v0/health"}"#);
        assert_eq!(next(&mut rx).await["type"], "ws-error");
        assert_eq!(next(&mut rx).await["code"], 1008);
        assert!(upstream.opened.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_refused_socket_errors_then_closes_abnormally() {
        let (mut s, mut rx, _, _) = session();
        s.handle(r#"{"type":"ws-open","id":"r","path":"/refused"}"#);
        assert_eq!(next(&mut rx).await["type"], "ws-error");
        assert_eq!(next(&mut rx).await["code"], 1006);
    }

    #[tokio::test]
    async fn a_new_document_drops_the_sockets_of_the_old_one_and_noise_is_ignored() {
        let (mut s, mut rx, upstream, _) = session();
        s.handle("not json");
        s.handle(r#"{"type":"something-else"}"#);
        s.handle(r#"{"type":"ws-open","id":"o","path":"/ws"}"#);
        assert_eq!(next(&mut rx).await["type"], "ws-open");
        s.handle(r#"{"type":"hello"}"#);
        s.handle(r#"{"type":"ws-send","id":"o","data":"late"}"#);
        upstream.one_is_gone.notified().await;
        assert!(rx.try_recv().is_err());
    }
}

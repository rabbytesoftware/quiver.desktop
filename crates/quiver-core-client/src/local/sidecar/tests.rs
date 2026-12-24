use super::process::{describe_event, pump_events, read_stream, CoreEvent};
use super::*;
use crate::transport::WsStream;
use crate::Error;
use ::http::{Request, Response};
use std::result::Result;
use std::time::Duration;

mod one_core_at_a_time;
mod starting_core;
mod waiting;
mod whose_core;

enum Peer {
    Healthy,
    AStranger,
    Absent,
    Hung,
}

struct StubTransport(Peer);

#[async_trait::async_trait]
impl Transport for StubTransport {
    async fn request(
        &self,
        _req: Request<Vec<u8>>,
    ) -> Result<Response<Vec<u8>>, Error> {
        match self.0 {
            Peer::Healthy => Ok(Response::builder()
                .status(200)
                .body(br#"{"status":"ok"}"#.to_vec())
                .unwrap()),
            Peer::AStranger => Ok(Response::builder().status(404).body(Vec::new()).unwrap()),
            Peer::Absent => Err(Error::Connect("connection refused".into())),
            Peer::Hung => std::future::pending().await,
        }
    }

    async fn open_ws(
        &self,
        _path: &str,
    ) -> Result<WsStream, Error> {
        unreachable!("the health probe never opens a WebSocket")
    }
}

#[tokio::test(start_paused = true)]
async fn what_a_core_says_is_told_from_a_refusal_and_from_silence() {
    for (peer, reply) in [
        (Peer::Healthy, Reply::Good),
        (Peer::AStranger, Reply::Bad),
        (Peer::Absent, Reply::Refused),
        (Peer::Hung, Reply::Silent),
    ] {
        let peer = Arc::new(StubTransport(peer));
        let peer = Overheard::by(Default::default(), peer, StarterId::new());
        assert_eq!(peer.health().await.reply, reply);
        assert_eq!(peer.request_shutdown().await, reply);
    }
}

fn described(event: CoreEvent) -> (log::Level, String) {
    describe_event(&event)
}

#[test]
fn stdout_from_the_daemon_reaches_the_log_at_debug() {
    let (level, line) = described(CoreEvent::Stdout(
        b"starting quiver daemon on unix://\n".to_vec(),
    ));
    assert_eq!(level, log::Level::Debug);
    assert_eq!(line, "[core] starting quiver daemon on unix://");
}

#[test]
fn stderr_from_the_daemon_reaches_the_log_loudly() {
    let (level, line) = described(CoreEvent::Stderr(
        b"listen npipe \\\\.\\pipe\\quiver: address already in use\n".to_vec(),
    ));
    assert_eq!(level, log::Level::Warn);
    assert!(line.contains("address already in use"), "got {line:?}");
}

#[test]
fn a_stream_error_is_logged_as_an_error() {
    let (level, line) = described(CoreEvent::Error("stdout is not utf-8".into()));
    assert_eq!(level, log::Level::Error);
    assert!(line.contains("stdout is not utf-8"), "got {line:?}");
}

#[test]
fn a_terminated_daemon_names_its_exit_code_and_signal() {
    let (level, line) = described(CoreEvent::Terminated {
        code: Some(1),
        signal: None,
    });
    assert_eq!(level, log::Level::Warn);
    assert!(line.contains("code: Some(1)"), "got {line:?}");
    assert!(line.contains("signal: None"), "got {line:?}");
    let asked = CoreEvent::Terminated {
        code: Some(0),
        signal: None,
    };
    assert_eq!(described(asked).0, log::Level::Info);
}

#[tokio::test]
async fn the_pump_drains_the_stream_and_ends_with_it() {
    let (tx, rx) = tokio::sync::mpsc::channel(4);
    tx.send(CoreEvent::Stdout(b"one\n".to_vec()))
        .await
        .expect("the pump's channel must accept events");
    tx.send(CoreEvent::Stderr(b"two\n".to_vec()))
        .await
        .expect("the pump's channel must accept events");
    drop(tx);

    tokio::time::timeout(Duration::from_secs(5), pump_events(rx))
        .await
        .expect("the pump must end when the daemon's stream closes");
}

#[tokio::test]
async fn a_stream_is_read_line_by_line_and_the_unterminated_tail_is_kept() {
    use tokio::io::AsyncWriteExt;

    let (mut writer, reader) = tokio::io::duplex(64);
    let (tx, mut rx) = tokio::sync::mpsc::channel(8);
    let reading = tokio::spawn(read_stream(Some(reader), tx, CoreEvent::Stdout));

    writer.write_all(b"one\ntw").await.unwrap();
    writer.write_all(b"o\nlast words").await.unwrap();
    drop(writer);
    reading.await.unwrap();

    let mut lines = Vec::new();
    while let Some(CoreEvent::Stdout(bytes)) = rx.recv().await {
        lines.push(String::from_utf8(bytes).unwrap());
    }
    assert_eq!(lines, ["one\n", "two\n", "last words"]);
}

#[tokio::test]
async fn a_missing_stream_ends_at_once() {
    let (tx, mut rx) = tokio::sync::mpsc::channel(1);
    read_stream(None::<tokio::io::DuplexStream>, tx, CoreEvent::Stderr).await;
    assert!(rx.recv().await.is_none());
}

use super::process::{describe_event, pump_events, read_stream, CoreEvent};
use super::process::{health_ok, request_shutdown, take_spawned};
use super::*;
use crate::local::LocalHost;
use crate::transport::WsStream;
use crate::Error;
use ::http::{Request, Response};
use std::result::Result;
use std::sync::Mutex;
use std::time::Duration;

fn test_host() -> LocalHost {
    #[cfg(unix)]
    return LocalHost::Unix("/tmp/quiver-test.sock".into());
    #[cfg(windows)]
    return LocalHost::Pipe("quiver-test".into());
}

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

#[tokio::test]
async fn a_daemon_that_answers_health_is_reported_running() {
    assert!(health_ok(&StubTransport(Peer::Healthy)).await);
}

#[tokio::test]
async fn an_unreachable_address_is_not_reported_running() {
    assert!(!health_ok(&StubTransport(Peer::Absent)).await);
}

#[tokio::test(start_paused = true)]
async fn a_daemon_that_accepts_and_never_answers_is_not_waited_for() {
    assert!(!health_ok(&StubTransport(Peer::Hung)).await);
}

#[tokio::test]
async fn a_process_that_is_not_quiver_core_is_not_reported_running() {
    assert!(!health_ok(&StubTransport(Peer::AStranger)).await);
}

#[derive(Debug, PartialEq)]
struct FakeChild(u32);

#[test]
fn a_spawned_child_is_taken_exactly_once() {
    let slot = Mutex::new(Some(FakeChild(4242)));
    assert_eq!(take_spawned(&slot), Some(FakeChild(4242)));
    assert_eq!(
        take_spawned(&slot),
        None,
        "the second reap must find nothing: both exit events fire, and a \
			 re-kill targets a pid that is no longer ours"
    );
}

#[test]
fn the_lock_is_free_once_the_child_is_out_of_it() {
    let slot = Mutex::new(Some(FakeChild(1)));
    let child = take_spawned(&slot);
    assert!(child.is_some(), "the child must come out");
    assert!(
        slot.try_lock().is_ok(),
        "the kill runs after this point, so the lock must already be released"
    );
}

#[tokio::test]
async fn a_daemon_this_app_did_not_spawn_is_left_alone() {
    let manager = SidecarManager::new(LocalConfig {
        host: test_host(),
        dev_home: None,
        bundled_binary: None,
    });

    manager.reap(&StubTransport(Peer::Healthy)).await;

    assert!(
        manager
            .child
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .is_none(),
        "only `spawn` may fill this slot"
    );
}

const TICK: Duration = Duration::from_millis(50);

#[tokio::test]
async fn a_daemon_that_accepts_shutdown_is_not_killed() {
    assert!(request_shutdown(&StubTransport(Peer::Healthy), TICK).await);
}

#[tokio::test]
async fn a_refused_or_unreachable_or_hung_shutdown_reports_failure() {
    assert!(!request_shutdown(&StubTransport(Peer::AStranger), TICK).await);
    assert!(!request_shutdown(&StubTransport(Peer::Absent), TICK).await);
    assert!(!request_shutdown(&StubTransport(Peer::Hung), TICK).await);
}

fn described(event: CoreEvent) -> (log::Level, String) {
    describe_event(&event).expect("this event must reach the log")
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

#[cfg(unix)]
#[tokio::test]
async fn a_daemon_that_exited_is_collected_even_while_its_pipes_stay_open() {
    use std::process::Stdio;
    use std::sync::{Arc, Mutex};

    let mut child = tokio::process::Command::new("sh")
        .args(["-c", "sleep 30 & exit 0"])
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .expect("spawn sh");
    let pid = child.id().expect("pid");
    let _stdout = child.stdout.take();
    let slot = Arc::new(Mutex::new(Some(child)));
    super::process::reap_when_exited(Arc::clone(&slot)).await;
    assert!(
        !std::path::Path::new(&format!("/proc/{pid}")).exists(),
        "the exited daemon was left as a zombie"
    );
    let status = slot.lock().unwrap().as_mut().unwrap().try_wait().unwrap();
    assert!(status.is_some_and(|s| s.success()));
}

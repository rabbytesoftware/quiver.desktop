use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::{Child, ChildStderr, ChildStdout};
use tokio::sync::mpsc;

use crate::transport::Transport;

pub(super) fn take_spawned<C>(slot: &Mutex<Option<C>>) -> Option<C> {
    slot.lock().unwrap_or_else(|e| e.into_inner()).take()
}

pub(super) fn kill(child: &mut Child) {
    let pid = child
        .id()
        .map_or_else(|| "?".to_string(), |p| p.to_string());
    match child.start_kill() {
        Ok(()) => log::info!("[local] killed the quiver.core we spawned (pid {pid})"),
        Err(e) => log::warn!("[local] could not kill quiver.core (pid {pid}): {e}"),
    }
}

pub(super) async fn request_shutdown(
    transport: &dyn Transport,
    timeout: Duration,
) -> bool {
    let Ok(req) = ::http::Request::builder()
        .method("POST")
        .uri("quiver://localhost/v0/system/shutdown")
        .body(Vec::new())
    else {
        return false;
    };
    matches!(
        tokio::time::timeout(timeout, transport.request(req)).await,
        Ok(Ok(resp)) if resp.status().is_success()
    )
}

#[derive(Debug)]
pub(super) enum CoreEvent {
    Stdout(Vec<u8>),
    Stderr(Vec<u8>),
    Error(String),
    Terminated {
        code: Option<i32>,
        signal: Option<i32>,
    },
}

pub(super) fn spawn_supervisor(
    slot: Arc<Mutex<Option<Child>>>,
    stdout: Option<ChildStdout>,
    stderr: Option<ChildStderr>,
) {
    let (tx, rx) = mpsc::channel(32);
    tokio::spawn(reap_when_exited(Arc::clone(&slot)));
    tokio::spawn(async move {
        let pump = tokio::spawn(pump_events(rx));
        tokio::join!(
            read_stream(stdout, tx.clone(), CoreEvent::Stdout),
            read_stream(stderr, tx.clone(), CoreEvent::Stderr),
        );
        let status = slot
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_mut()
            .and_then(|child| child.try_wait().ok().flatten());
        if let Some(status) = status {
            let _ = tx
                .send(CoreEvent::Terminated {
                    code: status.code(),
                    signal: signal_of(&status),
                })
                .await;
        }
        drop(tx);
        let _ = pump.await;
    });
}

const ANSWERS_WITHIN: Duration = Duration::from_secs(2);
const REAP_POLL: Duration = Duration::from_millis(200);

pub(super) async fn reap_when_exited(slot: Arc<Mutex<Option<Child>>>) {
    loop {
        {
            let mut guard = slot.lock().unwrap_or_else(|e| e.into_inner());
            match guard.as_mut() {
                None => return,
                Some(child) => match child.try_wait() {
                    Ok(None) => {}
                    Ok(Some(_)) | Err(_) => return,
                },
            }
        }
        tokio::time::sleep(REAP_POLL).await;
    }
}

#[cfg(unix)]
fn signal_of(status: &std::process::ExitStatus) -> Option<i32> {
    std::os::unix::process::ExitStatusExt::signal(status)
}

#[cfg(not(unix))]
fn signal_of(_status: &std::process::ExitStatus) -> Option<i32> {
    None
}

pub(super) async fn read_stream<R>(
    stream: Option<R>,
    tx: mpsc::Sender<CoreEvent>,
    wrap: fn(Vec<u8>) -> CoreEvent,
) where
    R: AsyncRead + Unpin,
{
    let Some(mut stream) = stream else { return };
    let mut pending = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        match stream.read(&mut chunk).await {
            Ok(0) => break,
            Ok(n) => {
                pending.extend_from_slice(&chunk[..n]);
                while let Some(newline) = pending.iter().position(|b| *b == b'\n') {
                    let line: Vec<u8> = pending.drain(..=newline).collect();
                    if tx.send(wrap(line)).await.is_err() {
                        return;
                    }
                }
            }
            Err(e) => {
                let _ = tx.send(CoreEvent::Error(e.to_string())).await;
                break;
            }
        }
    }
    if !pending.is_empty() {
        let _ = tx.send(wrap(pending)).await;
    }
}

pub(super) async fn pump_events(mut events: mpsc::Receiver<CoreEvent>) {
    while let Some(event) = events.recv().await {
        if let Some((level, line)) = describe_event(&event) {
            log::log!(level, "{line}");
        }
    }
}

pub(super) fn describe_event(event: &CoreEvent) -> Option<(log::Level, String)> {
    match event {
        CoreEvent::Stdout(bytes) => Some((log::Level::Debug, core_line(bytes))),
        CoreEvent::Stderr(bytes) => Some((log::Level::Warn, core_line(bytes))),
        CoreEvent::Error(e) => Some((log::Level::Error, format!("[core] {e}"))),
        CoreEvent::Terminated { code, signal } => Some((
            log::Level::Warn,
            format!("[core] daemon exited — code: {code:?}, signal: {signal:?}"),
        )),
    }
}

fn core_line(bytes: &[u8]) -> String {
    format!("[core] {}", String::from_utf8_lossy(bytes).trim_end())
}

pub(super) async fn health_ok(transport: &dyn Transport) -> bool {
    let req = match ::http::Request::builder()
        .method("GET")
        .uri("quiver://localhost/v0/health")
        .body(Vec::new())
    {
        Ok(r) => r,
        Err(_) => return false,
    };
    let answer = tokio::time::timeout(ANSWERS_WITHIN, transport.request(req)).await;
    matches!(answer, Ok(Ok(answer)) if answer.status().is_success())
}

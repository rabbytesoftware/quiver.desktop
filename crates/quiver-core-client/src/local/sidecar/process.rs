use std::process::ExitStatus;
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::{ChildStderr, ChildStdout};
use tokio::sync::mpsc;

use super::hearing::Reply;
use crate::transport::Transport;

const ANSWERS_WITHIN: Duration = Duration::from_secs(2);
const TAKES_WITHIN: Duration = Duration::from_secs(3);

pub(super) async fn request_shutdown(transport: &dyn Transport) -> Reply {
    Reply::to("POST", "/v0/system/shutdown", TAKES_WITHIN, transport).await
}

pub(super) async fn health(transport: &dyn Transport) -> Reply {
    Reply::to("GET", "/v0/health", ANSWERS_WITHIN, transport).await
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

pub(super) fn log_output(
    stdout: Option<ChildStdout>,
    stderr: Option<ChildStderr>,
) {
    let (tx, rx) = mpsc::channel(32);
    tokio::spawn(read_stream(stdout, tx.clone(), CoreEvent::Stdout));
    tokio::spawn(read_stream(stderr, tx, CoreEvent::Stderr));
    tokio::spawn(pump_events(rx));
}

pub(super) fn log_end(status: &ExitStatus) {
    let (level, line) = describe_event(&CoreEvent::Terminated {
        code: status.code(),
        signal: signal_of(status),
    });
    log::log!(level, "{line}");
}

#[cfg(unix)]
fn signal_of(status: &ExitStatus) -> Option<i32> {
    std::os::unix::process::ExitStatusExt::signal(status)
}

#[cfg(not(unix))]
fn signal_of(_status: &ExitStatus) -> Option<i32> {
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
        let (level, line) = describe_event(&event);
        log::log!(level, "{line}");
    }
}

pub(super) fn describe_event(event: &CoreEvent) -> (log::Level, String) {
    match event {
        CoreEvent::Stdout(bytes) => (log::Level::Debug, core_line(bytes)),
        CoreEvent::Stderr(bytes) => (log::Level::Warn, core_line(bytes)),
        CoreEvent::Error(e) => (log::Level::Error, format!("[core] {e}")),
        CoreEvent::Terminated { code, signal } => {
            let level = match code {
                Some(0) => log::Level::Info,
                _ => log::Level::Warn,
            };
            let how = format!("code: {code:?}, signal: {signal:?}");
            (level, format!("[core] daemon exited — {how}"))
        }
    }
}

fn core_line(bytes: &[u8]) -> String {
    format!("[core] {}", String::from_utf8_lossy(bytes).trim_end())
}

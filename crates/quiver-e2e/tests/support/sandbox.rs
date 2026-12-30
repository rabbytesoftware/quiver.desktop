use std::collections::BTreeSet;
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::path::Path;
use std::process::Command;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

use super::daemon::enc;
use super::events::wait::{within, SHORT};
use super::home::Home;

pub fn tcp_listeners() -> BTreeSet<String> {
    ["/proc/net/tcp", "/proc/net/tcp6"]
        .iter()
        .flat_map(|file| {
            std::fs::read_to_string(file)
                .unwrap_or_default()
                .lines()
                .skip(1)
                .map(String::from)
                .collect::<Vec<_>>()
        })
        .filter_map(|line| {
            let mut cols = line.split_whitespace();
            let local = cols.nth(1)?;
            (cols.nth(1)? == "0A").then(|| local.to_string())
        })
        .collect()
}

pub fn socket_name(identity: &str) -> String {
    let out = Command::new("sh")
        .arg("-c")
        .arg(r#"printf %s "$1" | sha256sum | cut -c1-12"#)
        .arg("_")
        .arg(identity)
        .output()
        .expect("sha256sum");
    format!("{}.sock", String::from_utf8_lossy(&out.stdout).trim())
}

pub fn run_dir(home: &Home) -> (u32, Vec<String>) {
    let dir = home.quiver().join("run");
    let mode = std::fs::metadata(&dir)
        .map(|m| m.permissions().mode() & 0o777)
        .unwrap_or(0);
    let mut sockets: Vec<String> = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_socket()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    sockets.sort();
    (mode, sockets)
}

pub async fn ui_request(
    socket: &Path,
    identity: &str,
    rest: &str,
    headers: &[(&str, &str)],
) -> (u16, String) {
    let what = format!("Core to answer {rest} of {identity}");
    within(&what, SHORT, answer(socket, identity, rest, headers)).await
}

async fn answer(
    socket: &Path,
    identity: &str,
    rest: &str,
    headers: &[(&str, &str)],
) -> (u16, String) {
    let mut stream = UnixStream::connect(socket).await.expect("connect");
    let mut head = format!(
        "GET /v0/ui/{}{rest} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n",
        enc(identity)
    );
    for (name, value) in headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes()).await.expect("write");
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).await.expect("read");
    let text = String::from_utf8_lossy(&raw).into_owned();
    let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
    let status = head
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    (status, body.to_string())
}

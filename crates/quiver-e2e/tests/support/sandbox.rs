use std::collections::BTreeSet;
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::path::Path;
use std::process::Command;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

use super::daemon::enc;
use super::home::Home;

const PAGE_AT_LEAST: i32 = 50;
const ONE_DEEPER: usize = 3;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    fn parse(
        size: &str,
        place: &str,
    ) -> Option<Self> {
        let (width, height) = size.split_once('+')?.0.split_once('x')?;
        let (x, y) = place.trim_start_matches('+').split_once('+')?;
        Some(Self {
            x: x.parse().ok()?,
            y: y.parse().ok()?,
            width: width.parse().ok()?,
            height: height.parse().ok()?,
        })
    }
}

struct TreeLine<'a> {
    depth: usize,
    id: &'a str,
    title: Option<&'a str>,
    rect: Rect,
}

impl<'a> TreeLine<'a> {
    fn parse(line: &'a str) -> Option<Self> {
        let (id, rest) = line.trim().split_once(' ')?;
        if !id.starts_with("0x") {
            return None;
        }
        let mut geometry = rest.split_whitespace().rev();
        let (place, size) = (geometry.next()?, geometry.next()?);
        Some(Self {
            depth: line.len() - line.trim_start().len(),
            id,
            title: rest.trim_start().strip_prefix('"').and_then(|rest| {
                let (title, _) = rest.split_once('"')?;
                Some(title)
            }),
            rect: Rect::parse(size, place)?,
        })
    }

    fn can_be_a_page(&self) -> bool {
        self.rect.width >= PAGE_AT_LEAST && self.rect.height >= PAGE_AT_LEAST
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TitledWindow {
    pub id: u32,
    pub rect: Rect,
    pub pages: Vec<Rect>,
}

fn is_viewable(id: &str) -> bool {
    Command::new("xwininfo")
        .args(["-id", id])
        .output()
        .is_ok_and(|out| String::from_utf8_lossy(&out.stdout).contains("IsViewable"))
}

pub fn window_titled(title: &str) -> Option<TitledWindow> {
    let out = Command::new("xwininfo")
        .args(["-root", "-tree"])
        .output()
        .expect("run xwininfo");
    let text = String::from_utf8_lossy(&out.stdout);
    let mut lines = text.lines().filter_map(TreeLine::parse);
    let window = lines
        .find(|line| line.title == Some(title) && line.can_be_a_page() && is_viewable(line.id))?;
    let pages = lines
        .take_while(|line| line.depth > window.depth)
        .filter(|line| line.depth == window.depth + ONE_DEEPER)
        .filter(|line| line.can_be_a_page() && is_viewable(line.id))
        .map(|line| line.rect)
        .collect();
    let digits = window.id.trim_start_matches("0x");
    Some(TitledWindow {
        id: u32::from_str_radix(digits, 16).expect("the id of a window"),
        rect: window.rect,
        pages,
    })
}

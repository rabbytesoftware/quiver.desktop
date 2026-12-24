use std::future::Future;
use std::path::PathBuf;
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpStream, UnixStream};
use tokio_tungstenite::tungstenite::http::HeaderValue;

use super::events::core_events::CoreEvents;
use super::events::folder_events::FolderEvents;
use super::events::wait::within;
use super::wire::Wire;

#[derive(Clone)]
pub enum Endpoint {
    Unix(PathBuf),
    Tcp(u16),
}

#[derive(Clone)]
pub struct Daemon {
    endpoint: Endpoint,
    bearer: Option<String>,
}

pub struct Reply {
    pub status: u16,
    pub body: String,
}

impl Reply {
    /// The envelope's `data` (every v0 answer is `{success, error, data}`), or the raw document when unwrapped.
    pub fn data<T: DeserializeOwned>(&self) -> Option<T> {
        let doc: Value = serde_json::from_str(&self.body).ok()?;
        let inner = match doc.get("success") {
            Some(_) => doc.get("data").cloned().unwrap_or(Value::Null),
            None => doc,
        };
        serde_json::from_value(inner).ok()
    }

    pub fn json(&self) -> Value {
        self.data().unwrap_or(Value::Null)
    }
}

/// The catalog identity of a namespace, percent-encoded the way the product encodes it in a route.
pub fn enc(ns: &str) -> String {
    ns.replace('%', "%25")
        .replace('@', "%40")
        .replace('/', "%2F")
}

impl Daemon {
    pub fn unix(socket: PathBuf) -> Self {
        Self {
            endpoint: Endpoint::Unix(socket),
            bearer: None,
        }
    }

    pub fn tcp(port: u16) -> Self {
        Self {
            endpoint: Endpoint::Tcp(port),
            bearer: None,
        }
    }

    pub fn with_bearer(
        mut self,
        token: &str,
    ) -> Self {
        self.bearer = Some(token.to_string());
        self
    }

    pub async fn get(
        &self,
        path: &str,
    ) -> std::io::Result<Reply> {
        self.request("GET", path, None).await
    }

    pub async fn post(
        &self,
        path: &str,
        body: Option<Value>,
    ) -> std::io::Result<Reply> {
        self.request("POST", path, Some(body.unwrap_or(Value::Null)))
            .await
    }

    pub async fn patch(
        &self,
        path: &str,
        body: Value,
    ) -> std::io::Result<Reply> {
        self.request("PATCH", path, Some(body)).await
    }

    async fn request(
        &self,
        method: &str,
        path: &str,
        body: Option<Value>,
    ) -> std::io::Result<Reply> {
        exchange(self.connect().await?, method, path, &self.bearer, body).await
    }

    pub async fn connect(&self) -> std::io::Result<Box<dyn Wire>> {
        Ok(match &self.endpoint {
            Endpoint::Unix(socket) => Box::new(UnixStream::connect(socket).await?),
            Endpoint::Tcp(port) => Box::new(TcpStream::connect(("127.0.0.1", *port)).await?),
        })
    }

    pub fn authorization(&self) -> Option<HeaderValue> {
        let bearer = self.bearer.as_ref()?;
        HeaderValue::from_str(&format!("Bearer {bearer}")).ok()
    }

    pub async fn until<T, F, Fut>(
        &self,
        what: &str,
        limit: Duration,
        check: F,
    ) -> T
    where
        F: FnMut() -> Fut,
        Fut: Future<Output = Option<T>>,
    {
        within(what, limit, self.first(check)).await
    }

    async fn first<T, F, Fut>(
        &self,
        mut check: F,
    ) -> T
    where
        F: FnMut() -> Fut,
        Fut: Future<Output = Option<T>>,
    {
        loop {
            let mut events = self.events().await;
            if let Some(found) = found_before_the_end(&mut events, &mut check).await {
                return found;
            }
        }
    }

    async fn events(&self) -> CoreEvents {
        let signs = FolderEvents::of(self.signs_of_life());
        loop {
            signs.watch_what_is_there();
            if let Ok(events) = CoreEvents::of(self).await {
                return events;
            }
            signs.next().await;
        }
    }

    fn signs_of_life(&self) -> Vec<PathBuf> {
        let Endpoint::Unix(socket) = &self.endpoint else {
            return Vec::new();
        };
        let home = socket.parent().expect("the folder of the socket");
        vec![home.to_owned(), home.join("logs")]
    }

    pub async fn healthy(&self) -> bool {
        matches!(self.get("/v0/health").await, Ok(r) if r.status == 200)
    }
}

async fn found_before_the_end<T, F, Fut>(
    events: &mut CoreEvents,
    check: &mut F,
) -> Option<T>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Option<T>>,
{
    loop {
        if let Some(found) = check().await {
            return Some(found);
        }
        if !events.next().await {
            return None;
        }
    }
}

async fn exchange(
    mut stream: Box<dyn Wire>,
    method: &str,
    path: &str,
    bearer: &Option<String>,
    body: Option<Value>,
) -> std::io::Result<Reply> {
    let payload = body.filter(|b| !b.is_null()).map(|b| b.to_string());
    let mut head = format!("{method} {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n");
    if let Some(token) = bearer {
        head.push_str(&format!("Authorization: Bearer {token}\r\n"));
    }
    if let Some(p) = &payload {
        head.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            p.len()
        ));
    }
    head.push_str("\r\n");
    if let Some(p) = payload {
        head.push_str(&p);
    }
    stream.write_all(head.as_bytes()).await?;
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).await?;
    let text = String::from_utf8_lossy(&raw).into_owned();
    let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
    let status = head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let chunked = head
        .to_ascii_lowercase()
        .contains("transfer-encoding: chunked");
    Ok(Reply {
        status,
        body: if chunked {
            dechunk(body)
        } else {
            body.to_string()
        },
    })
}

fn dechunk(mut rest: &str) -> String {
    let mut out = String::new();
    while let Some((size, tail)) = rest.split_once("\r\n") {
        let Ok(n) = usize::from_str_radix(size.trim(), 16) else {
            break;
        };
        if n == 0 || tail.len() < n {
            break;
        }
        out.push_str(&tail[..n]);
        rest = tail[n..].trim_start_matches("\r\n");
    }
    out
}

mod endpoint;
mod exchange;
mod reply;
mod wire;

use std::future::Future;
use std::path::PathBuf;
use std::time::Duration;

use serde_json::Value;
use tokio_tungstenite::tungstenite::http::HeaderValue;

use super::events::core_events::CoreEvents;
use super::events::folder_events::FolderEvents;
use super::events::wait::within;

use endpoint::Endpoint;
use exchange::exchange;
pub use reply::Reply;
pub use wire::Wire;

#[derive(Clone)]
pub struct Daemon {
    endpoint: Endpoint,
    bearer: Option<String>,
}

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

    pub async fn delete(
        &self,
        path: &str,
    ) -> std::io::Result<Reply> {
        self.request("DELETE", path, None).await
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
        self.endpoint.connect().await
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

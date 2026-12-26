use futures_util::stream::{select_all, SelectAll};
use futures_util::StreamExt;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::StatusCode;
use tokio_tungstenite::tungstenite::{Error, Message};
use tokio_tungstenite::{client_async, WebSocketStream};

use crate::support::daemon::Daemon;
use crate::support::daemon::Wire;

const CHANNELS: [&str; 4] = [
    "/v0/runtime",
    "/v0/download",
    "/v0/arrow?user_installed=true",
    "/v0/arrow?user_installed=false",
];

pub struct CoreEvents {
    channels: SelectAll<WebSocketStream<Box<dyn Wire>>>,
}

impl CoreEvents {
    pub async fn of(core: &Daemon) -> Result<Self, Box<Error>> {
        let mut channels = Vec::new();
        for path in CHANNELS {
            match open(core, path).await {
                Err(error) if is_unknown(&error) => {}
                opened => channels.push(opened?),
            }
        }
        Ok(Self {
            channels: select_all(channels),
        })
    }

    pub async fn next(&mut self) -> bool {
        while let Some(Ok(message)) = self.channels.next().await {
            match message {
                Message::Text(_) | Message::Binary(_) => return true,
                Message::Close(_) => return false,
                Message::Ping(_) | Message::Pong(_) | Message::Frame(_) => {}
            }
        }
        false
    }
}

fn is_unknown(error: &Error) -> bool {
    match error {
        Error::Http(refusal) => refusal.status() == StatusCode::NOT_FOUND,
        _ => false,
    }
}

pub async fn open(
    core: &Daemon,
    path: &str,
) -> Result<WebSocketStream<Box<dyn Wire>>, Box<Error>> {
    let mut request = format!("ws://localhost{path}").into_client_request()?;
    if let Some(bearer) = core.authorization() {
        request.headers_mut().insert("Authorization", bearer);
    }
    let connected = core.connect().await.map_err(Error::from)?;
    let (channel, _) = client_async(request, connected).await?;
    Ok(channel)
}

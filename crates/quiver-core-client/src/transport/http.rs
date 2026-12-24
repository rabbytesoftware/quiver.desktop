//! The TCP transport, for a remote quiver.core over https with a bearer token.
//!
//! The local daemon does not come through here: it is reached over a unix
//! socket (`super::unix`) or, on Windows, a named pipe (`super::pipe`), both of
//! which only the current user can open.

mod certificate;
mod failure;
pub(crate) mod limits;
pub(crate) mod redirects;
#[cfg(test)]
pub(crate) mod test_authority;
mod web_address;
mod web_client;

use std::time::Duration;

use ::http::{self, Request, Response};
use async_trait::async_trait;
use tokio::net::TcpStream;
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use url::Url;

pub(crate) use certificate::named;
pub(crate) use failure::failure;
use limits::{Limits, SHIPPED};
pub(crate) use web_address::{is_https, over_https, web_address};
pub(crate) use web_client::web_client;

use super::{AsyncReadWrite, Error, StreamResponse, Transport, WsStream, STREAM_BUFFER};

/// The TCP address to dial for a WebSocket request: the host, and the port the
/// URI names — or the scheme's default when it names none.
///
/// This function exists because the obvious spelling is wrong.
/// `TcpStream::connect(authority)` looks like it works, and does for
/// `ws://127.0.0.1:5555`, but `ToSocketAddrs for &str` REQUIRES a `:port`: a
/// remote configured as `https://core.example.com` produces the authority
/// `core.example.com`, which fails at address parsing before a packet is sent —
/// so `wss://` never even reached the TLS it also was not doing.
///
/// Brackets come off an IPv6 literal host: they are URI syntax, not part of the
/// address, and `("[::1]", 443)` does not resolve.
fn ws_target(uri: &http::Uri) -> Result<(String, u16), Error> {
    // `into_client_request` (the only caller's only source of URIs) already
    // rejects a URI with no host — tungstenite's `IntoClientRequest` returns
    // `Error::Url(UrlError::NoHostName)` — so this arm has no reachable failure
    // path through the public API, the way unix.rs documents its own.
    let host = uri
        .host()
        .ok_or_else(|| Error::Protocol("ws url has no host".into()))?;
    let host = host
        .strip_prefix('[')
        .and_then(|h| h.strip_suffix(']'))
        .unwrap_or(host);
    let port = uri.port_u16().unwrap_or(match uri.scheme_str() {
        Some("wss") | Some("https") => 443,
        _ => 80,
    });
    Ok((host.to_string(), port))
}

pub struct HttpTransport {
    client: reqwest::Client,
    base_url: String,
    token: Option<String>,
}

impl HttpTransport {
    pub fn new(
        base_url: impl Into<String>,
        token: Option<String>,
    ) -> Self {
        Self::limited(base_url, token, SHIPPED)
    }

    #[allow(clippy::expect_used)]
    pub(crate) fn limited(
        base_url: impl Into<String>,
        token: Option<String>,
        limits: Limits,
    ) -> Self {
        let base_url = web_address(&base_url.into());
        Self {
            client: web_client()
                .connect_timeout(limits.connect)
                .timeout(limits.request)
                .redirect(redirects::policy(&base_url))
                .build()
                .expect("reqwest's default TLS backend must initialise"),
            base_url,
            token,
        }
    }

    pub(crate) fn is_secure(&self) -> bool {
        is_https(&self.base_url)
    }

    fn url(
        &self,
        path: &str,
    ) -> String {
        format!("{}{}", self.base_url, path)
    }

    fn ws_url(
        &self,
        path: &str,
    ) -> String {
        let base = self
            .base_url
            .replacen("https://", "wss://", 1)
            .replacen("http://", "ws://", 1);
        format!("{base}{path}")
    }

    fn refuse_a_move(
        &self,
        answer: &reqwest::Response,
    ) -> Result<(), Error> {
        let (asked, status) = (answer.url(), answer.status());
        redirects::move_to_https(&self.base_url, asked, status, answer.headers())
            .map_or(Ok(()), Err)
    }

    fn refused_upgrade(
        &self,
        path: &str,
        error: &tungstenite::Error,
    ) -> Error {
        let refused = Error::Protocol(error.to_string());
        let tungstenite::Error::Http(answer) = error else {
            return refused;
        };
        let Ok(asked) = Url::parse(&self.url(path)) else {
            return refused;
        };
        redirects::move_to_https(&self.base_url, &asked, answer.status(), answer.headers())
            .unwrap_or(refused)
    }

    fn auth_header(&self) -> Option<String> {
        self.token.as_ref().map(|t| format!("Bearer {t}"))
    }
}

#[async_trait]
impl Transport for HttpTransport {
    async fn request(
        &self,
        req: Request<Vec<u8>>,
    ) -> Result<Response<Vec<u8>>, Error> {
        let path_and_query = req
            .uri()
            .path_and_query()
            .map(|pq| pq.as_str().to_string())
            .unwrap_or_else(|| req.uri().path().to_string());

        let (parts, body) = req.into_parts();
        let mut out = self
            .client
            .request(parts.method, self.url(&path_and_query))
            .body(body);

        for (name, value) in parts.headers.iter() {
            if *name == http::header::HOST {
                continue;
            }
            out = out.header(name, value);
        }
        if let Some(auth) = self.auth_header() {
            out = out.header(reqwest::header::AUTHORIZATION, auth);
        }

        let resp = match out.send().await {
            Ok(resp) => resp,
            Err(error) => return Err(failure(&error)),
        };
        let status = resp.status();
        self.refuse_a_move(&resp)?;
        let mut headers = resp.headers().clone();
        redirects::name_places_as_core_does(&self.base_url, &mut headers);
        let bytes = resp
            .bytes()
            .await
            .map_err(|e| Error::Protocol(e.to_string()))?;

        let mut builder = Response::builder().status(status);
        if let Some(h) = builder.headers_mut() {
            for (name, value) in headers.iter() {
                h.insert(name, value.clone());
            }
        }
        builder
            .body(bytes.to_vec())
            .map_err(|e| Error::Protocol(e.to_string()))
    }

    async fn request_stream(
        &self,
        req: Request<Vec<u8>>,
        deadline: Duration,
    ) -> Result<StreamResponse, Error> {
        let path_and_query = req
            .uri()
            .path_and_query()
            .map(|pq| pq.as_str().to_string())
            .unwrap_or_else(|| req.uri().path().to_string());

        let (parts, body) = req.into_parts();
        let mut out = self
            .client
            .request(parts.method, self.url(&path_and_query))
            .timeout(deadline)
            .body(body);
        for (name, value) in parts.headers.iter() {
            if *name == http::header::HOST {
                continue;
            }
            out = out.header(name, value);
        }
        if let Some(auth) = self.auth_header() {
            out = out.header(reqwest::header::AUTHORIZATION, auth);
        }

        let mut resp = match out.send().await {
            Ok(resp) => resp,
            Err(error) => return Err(failure(&error)),
        };
        self.refuse_a_move(&resp)?;
        let status = resp.status().as_u16();

        let (tx, rx) = mpsc::channel(STREAM_BUFFER);
        tokio::spawn(async move {
            loop {
                let item = tokio::select! {
                    _ = tx.closed() => return,
                    chunk = resp.chunk() => match chunk {
                        Ok(Some(bytes)) => Ok(bytes.to_vec()),
                        Ok(None) => return,
                        Err(e) => Err(Error::Protocol(e.to_string())),
                    },
                };
                let failed = item.is_err();
                if tx.send(item).await.is_err() || failed {
                    return;
                }
            }
        });

        Ok(StreamResponse { status, chunks: rx })
    }

    async fn open_ws(
        &self,
        path: &str,
    ) -> Result<WsStream, Error> {
        let url = self.ws_url(path);
        let mut request = url
            .into_client_request()
            .map_err(|e| Error::Protocol(e.to_string()))?;
        if let Some(auth) = self.auth_header() {
            request.headers_mut().insert(
                tokio_tungstenite::tungstenite::http::header::AUTHORIZATION,
                auth.parse()
                    .map_err(|_| Error::Protocol("bad token".into()))?,
            );
        }

        let (host, port) = ws_target(request.uri())?;
        let stream = TcpStream::connect((host.as_str(), port))
            .await
            .map_err(|e| Error::Connect(e.to_string()))?;
        let boxed: Box<dyn AsyncReadWrite> = Box::new(stream);
        // `client_async_tls_with_config` rather than `client_async`: it reads
        // the scheme off the request (`uri_mode`) and, for `wss://`, runs a
        // real native-tls handshake against the socket — SNI and certificate
        // verification from the system trust store included — before the
        // WebSocket upgrade is written. `client_async` skipped all of that and
        // spoke plaintext WS at a TLS listener.
        //
        // `None` connector means native-tls's own defaults, which is what we
        // want: no custom roots, no verification turned off.
        let (ws, _) = tokio_tungstenite::client_async_tls_with_config(request, boxed, None, None)
            .await
            .map_err(|error| self.refused_upgrade(path, &error))?;
        Ok(ws)
    }
}

#[cfg(test)]
mod tests;

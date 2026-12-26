mod certificate;
mod connection_mark;
mod failure;
pub(crate) mod limits;
mod marking_body;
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
use connection_mark::ConnectionMark;
pub(crate) use failure::failure;
use failure::failure_before_an_answer;
use limits::{Limits, SHIPPED};
use marking_body::MarkingBody;
pub(crate) use web_address::{is_https, over_https, web_address};
pub(crate) use web_client::web_client;

use super::{AsyncReadWrite, Error, StreamResponse, Transport, WsStream, STREAM_BUFFER};

const HTTP_PORT: u16 = 80;
const HTTPS_PORT: u16 = 443;

fn ws_target(uri: &http::Uri) -> Result<(String, u16), Error> {
    let host = uri
        .host()
        .ok_or_else(|| Error::Protocol("ws url has no host".into()))?;
    let host = host
        .strip_prefix('[')
        .and_then(|h| h.strip_suffix(']'))
        .unwrap_or(host);
    let port = uri.port_u16().unwrap_or(match uri.scheme_str() {
        Some("wss") | Some("https") => HTTPS_PORT,
        _ => HTTP_PORT,
    });
    Ok((host.to_string(), port))
}

pub struct HttpTransport {
    client: Result<reqwest::Client, Error>,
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

    pub(crate) fn limited(
        base_url: impl Into<String>,
        token: Option<String>,
        limits: Limits,
    ) -> Self {
        let base_url = web_address(&base_url.into());
        let client = web_client()
            .connect_timeout(limits.connect)
            .timeout(limits.request)
            .redirect(redirects::policy(&base_url))
            .build();
        Self {
            client: client.map_err(failure),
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

    fn asking(
        &self,
        req: Request<Vec<u8>>,
        mark: ConnectionMark,
    ) -> Result<reqwest::RequestBuilder, Error> {
        let client = self.client.as_ref().map_err(Clone::clone)?;
        let uri = req.uri();
        let place = uri.path_and_query().map_or(uri.path(), |it| it.as_str());
        let url = self.url(place);
        let (parts, body) = req.into_parts();
        let body = reqwest::Body::wrap(MarkingBody::new(body, mark));
        let mut headers = parts.headers;
        headers.remove(http::header::HOST);
        let asking = client.request(parts.method, url).headers(headers);
        let asking = asking.body(body);
        Ok(match self.auth_header() {
            Some(auth) => asking.header(http::header::AUTHORIZATION, auth),
            None => asking,
        })
    }

    async fn answer_to(
        &self,
        req: Request<Vec<u8>>,
        deadline: Option<Duration>,
    ) -> Result<reqwest::Response, Error> {
        let mark = ConnectionMark::default();
        let asking = self.asking(req, mark.clone())?;
        let asking = match deadline {
            Some(deadline) => asking.timeout(deadline),
            None => asking,
        };
        let answer = asking.send().await;
        answer.map_err(|error| failure_before_an_answer(error, &mark))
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
        let resp = self.answer_to(req, None).await?;
        let status = resp.status();
        self.refuse_a_move(&resp)?;
        let mut headers = resp.headers().clone();
        redirects::name_places_as_core_does(&self.base_url, &mut headers);
        let bytes = resp.bytes().await.map_err(failure)?;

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
        let resp = self.answer_to(req, Some(deadline)).await?;
        self.refuse_a_move(&resp)?;
        let status = resp.status().as_u16();

        let (tx, rx) = mpsc::channel(STREAM_BUFFER);
        tokio::spawn(hand_on(resp, tx));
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
        let (ws, _) = tokio_tungstenite::client_async_tls_with_config(request, boxed, None, None)
            .await
            .map_err(|error| self.refused_upgrade(path, &error))?;
        Ok(ws)
    }
}

async fn hand_on(
    mut resp: reqwest::Response,
    reader: mpsc::Sender<Result<Vec<u8>, Error>>,
) {
    loop {
        let chunk = tokio::select! {
            _ = reader.closed() => return,
            chunk = resp.chunk() => chunk.map_err(failure).transpose(),
        };
        let Some(chunk) = chunk else {
            return;
        };
        let is_the_last = chunk.is_err();
        if reader
            .send(chunk.map(|bytes| bytes.to_vec()))
            .await
            .is_err()
            || is_the_last
        {
            return;
        }
    }
}

#[cfg(test)]
mod tests;

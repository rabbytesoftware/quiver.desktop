use std::time::Duration;

use ::http::{self, Request, Response};
use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::Request as HyperRequest;
use hyper_util::rt::TokioIo;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;

use super::{AsyncReadWrite, Error, StreamResponse, WsStream, STREAM_BUFFER};

fn upstream_request(req: Request<Vec<u8>>) -> Result<HyperRequest<Full<Bytes>>, Error> {
    let path_and_query = req
        .uri()
        .path_and_query()
        .map(|pq| pq.as_str().to_string())
        .unwrap_or_else(|| req.uri().path().to_string());

    let (parts, body) = req.into_parts();
    let mut builder = HyperRequest::builder()
        .method(parts.method)
        .uri(path_and_query);

    if let Some(headers) = builder.headers_mut() {
        for (name, value) in parts.headers.iter() {
            headers.insert(name, value.clone());
        }
        if !headers.contains_key(http::header::HOST) {
            headers.insert(
                http::header::HOST,
                http::HeaderValue::from_static("localhost"),
            );
        }
    }

    builder
        .body(Full::<Bytes>::new(body.into()))
        .map_err(|e| Error::Protocol(e.to_string()))
}

pub(super) async fn request_over<S>(
    stream: S,
    req: Request<Vec<u8>>,
) -> Result<Response<Vec<u8>>, Error>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let upstream = upstream_request(req)?;

    let (mut sender, conn) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
        .await
        .map_err(|e| Error::Protocol(e.to_string()))?;
    tokio::spawn(async move {
        let _ = conn.await;
    });

    let resp = sender
        .send_request(upstream)
        .await
        .map_err(|e| Error::Protocol(e.to_string()))?;
    let (rp, rb) = resp.into_parts();
    let collected = rb
        .collect()
        .await
        .map_err(|e| Error::Protocol(e.to_string()))?
        .to_bytes()
        .to_vec();

    let mut out = Response::builder().status(rp.status);
    if let Some(headers) = out.headers_mut() {
        for (name, value) in rp.headers.iter() {
            headers.insert(name, value.clone());
        }
    }
    out.body(collected)
        .map_err(|e| Error::Protocol(e.to_string()))
}

pub(super) async fn request_stream_over<S>(
    stream: S,
    req: Request<Vec<u8>>,
    deadline: Duration,
) -> Result<StreamResponse, Error>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let upstream = upstream_request(req)?;

    let (mut sender, conn) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
        .await
        .map_err(|e| Error::Protocol(e.to_string()))?;
    tokio::spawn(async move {
        let _ = conn.await;
    });

    let resp = tokio::time::timeout(deadline, sender.send_request(upstream))
        .await
        .map_err(|_| Error::Protocol("timed out waiting for the response".into()))?
        .map_err(|e| Error::Protocol(e.to_string()))?;
    let status = resp.status().as_u16();
    let mut body = resp.into_body();

    let (tx, rx) = mpsc::channel(STREAM_BUFFER);
    tokio::spawn(async move {
        let pump = async {
            loop {
                let frame = tokio::select! {
                    _ = tx.closed() => return,
                    frame = body.frame() => match frame {
                        Some(frame) => frame,
                        None => return,
                    },
                };
                let item = match frame {
                    Ok(frame) => match frame.into_data() {
                        Ok(data) => Ok(data.to_vec()),
                        Err(_) => continue,
                    },
                    Err(e) => Err(Error::Protocol(e.to_string())),
                };
                let failed = item.is_err();
                if tx.send(item).await.is_err() || failed {
                    return;
                }
            }
        };
        if tokio::time::timeout(deadline, pump).await.is_err() {
            let _ = tx.send(Err(Error::Protocol("timed out".into()))).await;
        }
    });

    Ok(StreamResponse { status, chunks: rx })
}

pub(super) async fn open_ws_over<S>(
    stream: S,
    path: &str,
) -> Result<WsStream, Error>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let request = format!("ws://localhost{path}")
        .into_client_request()
        .map_err(|e| Error::Protocol(e.to_string()))?;
    let boxed: Box<dyn AsyncReadWrite> = Box::new(stream);
    let (ws, _) = tokio_tungstenite::client_async_tls_with_config(request, boxed, None, None)
        .await
        .map_err(|e| Error::Protocol(e.to_string()))?;
    Ok(ws)
}

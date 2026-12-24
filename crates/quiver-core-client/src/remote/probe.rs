//! The reachability probe.

use std::time::Duration;

use ::http::{Request, Response};
use tokio::time::timeout;

use super::{checked_address, HttpsOnly};
use crate::transport::http::{named, HttpTransport};
use crate::transport::Transport;
use crate::{Error, Result};

const HEALTH_TIMEOUT: Duration = Duration::from_secs(10);

fn health_request() -> Result<Request<Vec<u8>>> {
    Request::builder()
        .method("GET")
        .uri("quiver://localhost/v0/health")
        .body(Vec::new())
        .map_err(|e| Error::Health(e.to_string()))
}

pub async fn probe_health(transport: &dyn Transport) -> Result<()> {
    probe_within(transport, HEALTH_TIMEOUT).await
}

pub(crate) async fn is_well(transport: &dyn Transport) -> bool {
    let answer = answer_within(transport, HEALTH_TIMEOUT).await;
    answer.is_ok_and(|answer| answer.status().is_success())
}

pub(super) async fn probe_within(
    transport: &dyn Transport,
    limit: Duration,
) -> Result<()> {
    match answer_within(transport, limit).await {
        Ok(answer) => healthy(&answer),
        Err(error) => Err(unhealthy(named(error).await)),
    }
}

async fn answer_within(
    transport: &dyn Transport,
    limit: Duration,
) -> Result<Response<Vec<u8>>> {
    let answer = timeout(limit, transport.request(health_request()?)).await;
    answer.unwrap_or_else(|_| {
        let waited = limit.as_millis();
        Err(Error::Health(format!("timed out after {waited}ms")))
    })
}

fn healthy(answer: &Response<Vec<u8>>) -> Result<()> {
    if answer.status().is_success() {
        return Ok(());
    }
    let status = answer.status();
    Err(Error::Health(format!(
        "health check returned status {status}"
    )))
}

fn unhealthy(error: Error) -> Error {
    match error {
        Error::Certificate { .. } | Error::OnlyOverHttps { .. } => error,
        _ => Error::Health(format!("health check failed: {error}")),
    }
}

pub(crate) async fn check_remote_health(
    url: &str,
    https_only: &HttpsOnly,
) -> Result<String> {
    let address = checked_address(url, https_only).await?;
    probe_health(&HttpTransport::new(&address, None)).await?;
    Ok(address)
}

//! The reachability probe.

use std::time::Duration;

use super::settled_address;
use crate::transport::http::HttpTransport;
use crate::transport::Transport;
use crate::{Error, Result};

/// How long the reachability probe in [`RemoteConnection::start`] may take.
///
/// Its own deadline, and a short one, because it cannot share the transport's:
/// `http::REQUEST_TIMEOUT` has to sit above the proxy's 300s ceiling so that a
/// long proxied request is bounded by the proxy rather than silently truncated
/// here — and a probe that takes five and a half minutes to say "unreachable"
/// is not a probe. `tokio::time::timeout` at the call site rather than a second
/// `reqwest::Client` so that `unix::UnixTransport`, which has no reqwest client
/// at all, is covered by the same bound.
///
/// This is what a switch's `prepare` step blocks on (`ConnectionManager::switch_to`),
/// so it is also the longest a switch to a stalled peer can hold `switching`.
#[cfg(not(test))]
const HEALTH_TIMEOUT: Duration = Duration::from_secs(10);

/// Same constant, shortened under test, for the reason `proxy::PROXY_TIMEOUT`
/// documents: no `test-util` feature in this crate, so the wait is real.
#[cfg(test)]
const HEALTH_TIMEOUT: Duration = Duration::from_millis(20);

fn health_request() -> Result<::http::Request<Vec<u8>>> {
    ::http::Request::builder()
        .method("GET")
        .uri("quiver://localhost/v0/health")
        .body(Vec::new())
        .map_err(|e| Error::Health(e.to_string()))
}

pub async fn probe_health(transport: &dyn Transport) -> Result<()> {
    let req = health_request()?;
    match tokio::time::timeout(HEALTH_TIMEOUT, transport.request(req)).await {
        Ok(Ok(resp)) if resp.status().is_success() => Ok(()),
        Ok(Ok(resp)) => Err(Error::Health(format!(
            "health check returned status {}",
            resp.status()
        ))),
        Ok(Err(refused @ Error::Certificate { .. })) => Err(refused),
        Ok(Err(e)) => Err(Error::Health(format!("health check failed: {e}"))),
        Err(_) => Err(Error::Health(format!(
            "health check timed out after {}ms",
            HEALTH_TIMEOUT.as_millis()
        ))),
    }
}

pub async fn check_remote_health(url: impl Into<String>) -> Result<()> {
    let address = settled_address(&url.into()).await?;
    probe_health(&HttpTransport::new(address, None)).await
}

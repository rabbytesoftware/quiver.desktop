use std::future::Future;
use std::time::Duration;

pub const LONG: Duration = Duration::from_secs(120);
pub const SHORT: Duration = Duration::from_secs(30);

pub async fn within<T>(
    what: &str,
    limit: Duration,
    wait: impl Future<Output = T>,
) -> T {
    tokio::time::timeout(limit, wait)
        .await
        .unwrap_or_else(|_| panic!("timed out after {limit:?} waiting for {what}"))
}

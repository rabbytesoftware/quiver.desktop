use std::time::Duration;

use tokio::time::timeout;

use crate::transport::Transport;
use crate::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Reply {
    Good,
    Bad,
    Refused,
    Silent,
}

impl Reply {
    pub async fn to(
        method: &str,
        path: &str,
        within: Duration,
        transport: &dyn Transport,
    ) -> Self {
        let asked = ::http::Request::builder()
            .method(method)
            .uri(format!("quiver://localhost{path}"))
            .body(Vec::new());
        let Ok(asked) = asked else {
            return Self::Bad;
        };
        match timeout(within, transport.request(asked)).await {
            Ok(Ok(answer)) if answer.status().is_success() => Self::Good,
            Ok(Err(Error::Connect(_))) => Self::Refused,
            Ok(_) => Self::Bad,
            Err(_) => Self::Silent,
        }
    }
}

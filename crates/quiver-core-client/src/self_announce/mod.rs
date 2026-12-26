mod announced_rows;
mod api;
mod flow;
mod local_self_announce;
mod namespace;
mod self_announce_config;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use async_trait::async_trait;

use crate::transport::Transport;

pub use announced_rows::AnnouncedRows;
pub use flow::{announce_self, AnnounceOutcome};
pub use local_self_announce::LocalSelfAnnounce;
pub use self_announce_config::SelfAnnounceConfig;

pub const QUIVER_DESKTOP_NAMESPACE: &str = "github.com/rabbytesoftware/quiver.desktop";

#[async_trait]
pub trait SelfAnnounce: Send + Sync + 'static {
    async fn announce(
        &self,
        transport: Arc<dyn Transport>,
    );
}

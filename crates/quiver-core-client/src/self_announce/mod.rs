mod api;
mod flow;
mod namespace;

#[cfg(test)]
mod tests;

use std::sync::Arc;

use async_trait::async_trait;

use crate::transport::Transport;

pub use flow::{announce_self, AnnounceOutcome};

pub const QUIVER_DESKTOP_NAMESPACE: &str = "github.com/rabbytesoftware/quiver.desktop";

#[derive(Debug, Clone, Default)]
pub struct SelfAnnounceConfig {
    pub build_tag: Option<String>,
    pub build_channel: String,
}

pub trait AnnouncedRows: Send + Sync {
    fn list(&self) -> Vec<String>;
    fn add(
        &self,
        identity: &str,
    );
    fn drop_identity(
        &self,
        identity: &str,
    );
}

#[async_trait]
#[allow(clippy::double_must_use)]
pub trait SelfAnnounce: Send + Sync + 'static {
    async fn announce(
        &self,
        transport: Arc<dyn Transport>,
    );
}

pub struct LocalSelfAnnounce {
    config: SelfAnnounceConfig,
    rows: Option<Arc<dyn AnnouncedRows>>,
    on_adopted: Option<Arc<dyn Fn() + Send + Sync>>,
}

impl LocalSelfAnnounce {
    pub fn new(
        config: SelfAnnounceConfig,
        rows: Option<Arc<dyn AnnouncedRows>>,
        on_adopted: Option<Arc<dyn Fn() + Send + Sync>>,
    ) -> Self {
        Self {
            config,
            rows,
            on_adopted,
        }
    }
}

#[async_trait]
impl SelfAnnounce for LocalSelfAnnounce {
    async fn announce(
        &self,
        transport: Arc<dyn Transport>,
    ) {
        let outcome = announce_self(transport.as_ref(), &self.config, self.rows.as_deref()).await;
        if outcome.adopted {
            if let Some(on_adopted) = &self.on_adopted {
                on_adopted();
            }
        }
    }
}

use std::sync::Arc;

use async_trait::async_trait;

use super::{announce_self, AnnouncedRows, SelfAnnounce, SelfAnnounceConfig};
use crate::transport::Transport;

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

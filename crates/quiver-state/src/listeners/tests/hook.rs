use std::sync::Arc;

use async_trait::async_trait;
use tokio::sync::{mpsc, Notify};

use crate::listeners::SelfAnnounceHook;

pub(super) struct Hook {
    pub(super) announced: mpsc::UnboundedSender<()>,
    pub(super) park: Option<Arc<Notify>>,
}

#[async_trait]
impl SelfAnnounceHook for Hook {
    async fn announce_self(&self) {
        let _ = self.announced.send(());
        if let Some(park) = &self.park {
            park.notified().await;
        }
    }
}

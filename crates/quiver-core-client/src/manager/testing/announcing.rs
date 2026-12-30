use std::sync::Arc;

use async_trait::async_trait;
use tokio::sync::mpsc::UnboundedSender;

use crate::self_announce::SelfAnnounce;
use crate::transport::Transport;

pub(in crate::manager) struct Announcing(pub UnboundedSender<Arc<dyn Transport>>);

#[async_trait]
impl SelfAnnounce for Announcing {
    async fn announce(
        &self,
        transport: Arc<dyn Transport>,
    ) {
        self.0.send(transport).unwrap();
    }
}

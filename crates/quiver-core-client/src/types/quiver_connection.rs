use std::sync::Arc;

use async_trait::async_trait;

use super::{ConnectionConfig, CoreStatus};
use crate::transport::Transport;

#[async_trait]
pub trait QuiverConnection: Send + Sync {
    async fn start(&self) -> CoreStatus;
    async fn teardown(&self);
    async fn quit(&self) {
        self.teardown().await;
    }
    fn transport(&self) -> Arc<dyn Transport>;
    fn config(&self) -> &ConnectionConfig;
}

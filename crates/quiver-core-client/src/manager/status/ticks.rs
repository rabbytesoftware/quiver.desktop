use std::sync::Arc;

use async_trait::async_trait;

use super::Tick;

#[async_trait]
pub(in crate::manager) trait Ticks: Send {
    async fn next(&mut self) -> Option<Tick>;
}

pub(in crate::manager) type TickSource = Arc<dyn Fn() -> Box<dyn Ticks> + Send + Sync>;

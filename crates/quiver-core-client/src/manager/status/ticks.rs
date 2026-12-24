use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;

#[async_trait]
pub(in crate::manager) trait Ticks: Send {
    async fn wait(
        &mut self,
        how_long: Duration,
    ) -> Option<()>;

    fn begin(
        &mut self,
        allowed: Duration,
    );

    fn has_slept(&self) -> bool;
}

pub(in crate::manager) type TickSource = Arc<dyn Fn() -> Box<dyn Ticks> + Send + Sync>;

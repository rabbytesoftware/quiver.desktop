use async_trait::async_trait;

use super::CoreProcess;
use crate::Result;

#[async_trait]
pub(in crate::local::sidecar) trait StartsCore: Send + Sync {
    async fn start(&self) -> Result<Box<dyn CoreProcess>>;
}

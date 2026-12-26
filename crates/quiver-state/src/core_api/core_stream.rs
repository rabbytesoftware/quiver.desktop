use async_trait::async_trait;

use super::StreamEvent;

#[async_trait]
pub trait CoreStream: Send {
    async fn next(&mut self) -> StreamEvent;
}

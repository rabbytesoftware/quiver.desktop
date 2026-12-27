use async_trait::async_trait;

#[async_trait]
pub trait PlatformSource: Send + Sync {
    async fn platform(&self) -> Option<String>;
}

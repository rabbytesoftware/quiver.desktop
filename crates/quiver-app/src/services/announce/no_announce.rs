use async_trait::async_trait;
use quiver_state::listeners::SelfAnnounceHook;

pub struct NoAnnounce;

#[async_trait]
impl SelfAnnounceHook for NoAnnounce {
    async fn announce_self(&self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn the_state_hook_announces_nothing() {
        NoAnnounce.announce_self().await;
    }
}

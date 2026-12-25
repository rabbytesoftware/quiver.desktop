use std::sync::Arc;

use async_trait::async_trait;
use quiver_core_client::AnnouncedRows;
use quiver_state::listeners::SelfAnnounceHook;
use quiver_state::persistence::KeyValueStore;

pub(super) struct StoredRows(quiver_state::listeners::AnnouncedRows);

impl StoredRows {
    pub(super) fn local(store: Arc<dyn KeyValueStore>) -> Self {
        Self(quiver_state::listeners::AnnouncedRows::open(
            store,
            quiver_state::domain::LOCAL_CONNECTION_ID,
        ))
    }
}

impl AnnouncedRows for StoredRows {
    fn list(&self) -> Vec<String> {
        self.0.list()
    }

    fn add(
        &self,
        identity: &str,
    ) {
        self.0.add(identity);
    }

    fn drop_identity(
        &self,
        identity: &str,
    ) {
        self.0.drop_identity(identity);
    }
}

pub(super) struct NoAnnounce;

#[async_trait]
impl SelfAnnounceHook for NoAnnounce {
    async fn announce_self(&self) {}
}

#[cfg(test)]
mod tests {
    use quiver_state::persistence::InMemoryKeyValueStore;

    use super::*;

    #[test]
    fn rows_are_kept_in_the_store_under_the_local_connection() {
        let kv: Arc<dyn KeyValueStore> = Arc::new(InMemoryKeyValueStore::new());
        let rows = StoredRows::local(kv.clone());
        rows.add("ns@stable");
        rows.add("ns@beta");
        rows.drop_identity("ns@beta");
        assert_eq!(StoredRows::local(kv).list(), vec!["ns@stable"]);
    }

    #[tokio::test]
    async fn the_state_hook_announces_nothing() {
        NoAnnounce.announce_self().await;
    }
}

use std::sync::Arc;

use quiver_core_client::AnnouncedRows;

pub struct StoredRows(Arc<quiver_state::listeners::AnnouncedRows>);

impl StoredRows {
    pub fn new(rows: Arc<quiver_state::listeners::AnnouncedRows>) -> Self {
        Self(rows)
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

#[cfg(test)]
mod tests {
    use quiver_state::domain::LOCAL_CONNECTION_ID;
    use quiver_state::persistence::{InMemoryKeyValueStore, KeyValueStore};

    use super::*;

    #[test]
    fn rows_are_kept_in_the_store_under_the_local_connection() {
        let kv: Arc<dyn KeyValueStore> = Arc::new(InMemoryKeyValueStore::new());
        let stored = |kv: Arc<dyn KeyValueStore>| {
            let rows = quiver_state::listeners::AnnouncedRows::open(kv, LOCAL_CONNECTION_ID);
            StoredRows::new(Arc::new(rows))
        };
        let rows = stored(kv.clone());
        rows.add("ns@stable");
        rows.add("ns@beta");
        rows.drop_identity("ns@beta");
        assert_eq!(stored(kv).list(), vec!["ns@stable"]);
    }
}

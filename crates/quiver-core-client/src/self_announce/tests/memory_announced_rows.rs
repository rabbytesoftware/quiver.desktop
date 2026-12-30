use std::sync::Mutex;

use crate::self_announce::AnnouncedRows;

#[derive(Default)]
pub(super) struct MemoryAnnouncedRows {
    identities: Mutex<Vec<String>>,
}

impl MemoryAnnouncedRows {
    pub(super) fn new() -> Self {
        Self::default()
    }

    pub(super) fn with(identities: &[&str]) -> Self {
        Self {
            identities: Mutex::new(identities.iter().map(|s| s.to_string()).collect()),
        }
    }

    pub(super) fn snapshot(&self) -> Vec<String> {
        self.list()
    }
}

impl AnnouncedRows for MemoryAnnouncedRows {
    fn list(&self) -> Vec<String> {
        self.identities.lock().unwrap().clone()
    }

    fn add(
        &self,
        identity: &str,
    ) {
        let mut rows = self.identities.lock().unwrap();
        if !rows.iter().any(|known| known == identity) {
            rows.push(identity.to_string());
        }
    }

    fn drop_identity(
        &self,
        identity: &str,
    ) {
        self.identities
            .lock()
            .unwrap()
            .retain(|known| known != identity);
    }
}

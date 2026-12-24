use std::sync::Arc;

use tokio::sync::{Mutex, RwLock};

use super::merge::connections_of;
use super::saved_remotes::SavedRemotes;
use crate::remote::{AddressBook, HttpsOnly};
use crate::types::{EventSink, QuiverConnection};
use crate::Result;

#[derive(Clone)]
pub(super) struct MovedAddress {
    pub id: String,
    pub active: Arc<RwLock<Box<dyn QuiverConnection>>>,
    pub switching: Arc<Mutex<()>>,
    pub remotes: Arc<SavedRemotes>,
    pub https_only: Arc<HttpsOnly>,
    pub events: Arc<dyn EventSink>,
}

impl MovedAddress {
    async fn tell(self) {
        let _no_switch_is_under_way = self.switching.lock().await;
        let state = connections_of(&self.active, &self.remotes).await;
        self.events.emit_connection_changed(&state);
    }
}

impl AddressBook for MovedAddress {
    fn moved_to(
        &self,
        address: &str,
    ) -> Result<()> {
        self.remotes.move_to(&self.id, address)?;
        log::info!("[remote] {} moved to https", self.id);
        tokio::spawn(self.clone().tell());
        Ok(())
    }

    fn https_only(&self) -> &HttpsOnly {
        &self.https_only
    }
}

use std::sync::Arc;

use tokio::sync::{Mutex, RwLock};

use super::connections_of;
use super::persist::save_address;
use crate::remote::AddressBook;
use crate::stores::SettingsStore;
use crate::types::{EventSink, QuiverConnection};
use crate::Result;

#[derive(Clone)]
pub(super) struct MovedAddress {
    pub id: String,
    pub active: Arc<RwLock<Box<dyn QuiverConnection>>>,
    pub switching: Arc<Mutex<()>>,
    pub settings: Arc<dyn SettingsStore>,
    pub events: Arc<dyn EventSink>,
}

impl MovedAddress {
    async fn tell(self) {
        let _no_switch_is_under_way = self.switching.lock().await;
        let state = connections_of(&self.active, self.settings.as_ref()).await;
        self.events.emit_connection_changed(&state);
    }
}

impl AddressBook for MovedAddress {
    fn moved_to(
        &self,
        address: &str,
    ) -> Result<()> {
        save_address(self.settings.as_ref(), &self.id, address)?;
        tokio::spawn(self.clone().tell());
        Ok(())
    }
}

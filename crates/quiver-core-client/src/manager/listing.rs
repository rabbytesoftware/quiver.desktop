use std::sync::Arc;

use tokio::sync::{Mutex, RwLock};

use super::merge::connections_of;
use super::saved_remotes::SavedRemotes;
use crate::types::{ConnectionsState, EventSink, QuiverConnection};

pub(super) struct Listing {
    pub active: Arc<RwLock<Arc<dyn QuiverConnection>>>,
    pub remotes: Arc<SavedRemotes>,
    pub events: Arc<dyn EventSink>,
    pub telling: Mutex<()>,
}

impl Listing {
    pub async fn state(&self) -> ConnectionsState {
        connections_of(&self.active, &self.remotes).await
    }

    pub async fn tell(&self) {
        let _one_after_another = self.telling.lock().await;
        let state = self.state().await;
        self.events.emit_connection_changed(&state);
    }
}

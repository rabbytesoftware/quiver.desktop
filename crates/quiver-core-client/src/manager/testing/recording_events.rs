use std::sync::Mutex;

use tokio::sync::Notify;

use crate::types::{ConnectionsState, CoreStatus, EventSink};

#[derive(Default)]
pub(in crate::manager) struct RecordingEvents {
    pub changes: Mutex<Vec<ConnectionsState>>,
    told: Mutex<Vec<String>>,
    has_told: Notify,
}

impl RecordingEvents {
    pub fn told(&self) -> Vec<String> {
        self.told.lock().unwrap().clone()
    }

    pub async fn told_all(
        &self,
        count: usize,
    ) -> Vec<String> {
        loop {
            let more = self.has_told.notified();
            let told = self.told();
            if told.len() >= count {
                return told;
            }
            more.await;
        }
    }

    fn tell(
        &self,
        what: String,
    ) {
        self.told.lock().unwrap().push(what);
        self.has_told.notify_one();
    }
}

impl EventSink for RecordingEvents {
    fn emit_core_status(
        &self,
        status: CoreStatus,
    ) {
        self.tell(format!("{status:?}"));
    }

    fn emit_connection_changed(
        &self,
        state: &ConnectionsState,
    ) {
        self.changes.lock().unwrap().push(state.clone());
        self.tell(state.active_id.clone());
    }
}

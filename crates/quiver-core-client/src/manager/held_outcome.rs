use std::sync::Arc;

use crate::types::{ConnectionsState, CoreStatus, EventSink};

pub(super) struct HeldOutcome {
    events: Arc<dyn EventSink>,
}

impl HeldOutcome {
    pub(super) fn new(events: Arc<dyn EventSink>) -> Self {
        Self { events }
    }
}

impl EventSink for HeldOutcome {
    fn emit_core_status(
        &self,
        status: CoreStatus,
    ) {
        if status == CoreStatus::Starting {
            self.events.emit_core_status(status);
        }
    }

    fn emit_connection_changed(
        &self,
        state: &ConnectionsState,
    ) {
        self.events.emit_connection_changed(state);
    }
}

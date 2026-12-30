use super::{ConnectionsState, CoreStatus};

pub trait EventSink: Send + Sync + 'static {
    fn emit_core_status(
        &self,
        status: CoreStatus,
    );
    fn emit_connection_changed(
        &self,
        state: &ConnectionsState,
    );
}

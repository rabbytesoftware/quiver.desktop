use crate::manager::testing::{Hand, RecordingEvents};
use crate::manager::*;
use crate::stores::{MemorySecretStore, MemorySettingsStore};

pub(super) struct Harness {
    pub(super) manager: ConnectionManager,
    pub(super) events: Arc<RecordingEvents>,
    pub(super) settings: Arc<MemorySettingsStore>,
    pub(super) secrets: Arc<MemorySecretStore>,
    pub(super) hand: Hand,
}

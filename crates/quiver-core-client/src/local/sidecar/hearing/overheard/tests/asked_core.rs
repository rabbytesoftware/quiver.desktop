use std::sync::Arc;

use super::slow_transport::SlowTransport;
use crate::local::sidecar::cores::{CoreSlot, HeldCore};
use crate::local::sidecar::hearing::overheard::Overheard;
use crate::local::sidecar::testing::StandIn;
use crate::local::StarterId;

pub struct AskedCore {
    pub transport: Arc<SlowTransport>,
    pub slot: CoreSlot,
    pub socket: Overheard,
}

impl AskedCore {
    pub fn with_a_new_core() -> Self {
        let (transport, slot) = (Arc::new(SlowTransport::default()), CoreSlot::default());
        let cores = [slot.clone(), CoreSlot::default()];
        let core = Self {
            socket: Overheard::by(cores, transport.clone(), StarterId::new()),
            transport,
            slot,
        };
        core.starts_a_core();
        core
    }

    pub fn starts_a_core(&self) {
        let core = HeldCore::just_started(Box::new(StandIn::default()));
        self.slot.put(core);
    }
}

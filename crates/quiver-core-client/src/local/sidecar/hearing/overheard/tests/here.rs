use std::sync::Arc;

use super::late::Late;
use crate::local::sidecar::core_slot::CoreSlot;
use crate::local::sidecar::hearing::overheard::Overheard;
use crate::local::sidecar::held_core::HeldCore;
use crate::local::sidecar::testing::StandIn;

pub struct Here {
    pub late: Arc<Late>,
    pub slot: CoreSlot,
    pub socket: Overheard,
}

impl Here {
    pub fn with_a_new_core() -> Self {
        let (late, slot) = (Arc::new(Late::default()), CoreSlot::default());
        let cores = [slot.clone(), CoreSlot::default()];
        let here = Self {
            socket: Overheard::by(cores, late.clone()),
            late,
            slot,
        };
        here.starts_a_core();
        here
    }

    pub fn starts_a_core(&self) {
        let core = HeldCore::just_started(Box::new(StandIn::default()));
        self.slot.put(core);
    }
}

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::core_process::CoreProcess;
use super::core_slot::CoreSlot;
use super::phase::Phase;
use super::reply::Reply;

#[derive(Clone, Default)]
pub(super) struct OwnCore {
    core: CoreSlot,
    phase: Arc<Mutex<Phase>>,
}

impl OwnCore {
    pub fn put(
        &self,
        core: Box<dyn CoreProcess>,
    ) {
        self.core.put(core);
        *self.lock() = Phase::Starting;
    }

    pub fn is_running(&self) -> bool {
        self.core.is_running()
    }

    pub fn take_if_running(&self) -> Option<Box<dyn CoreProcess>> {
        self.core.take_if_running()
    }

    pub fn phase(&self) -> Phase {
        *self.lock()
    }

    pub fn heard(
        &self,
        reply: Reply,
    ) {
        let mut phase = self.lock();
        *phase = phase.asked_for_health(reply);
    }

    fn lock(&self) -> MutexGuard<'_, Phase> {
        self.phase.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

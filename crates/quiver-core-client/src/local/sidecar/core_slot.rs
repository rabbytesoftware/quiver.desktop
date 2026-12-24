use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::hearing::Reply;
use super::held_core::HeldCore;
use super::phase::Phase;

#[derive(Clone, Default)]
pub(super) struct CoreSlot {
    core: Arc<Mutex<Option<HeldCore>>>,
}

impl CoreSlot {
    pub fn put(
        &self,
        core: HeldCore,
    ) {
        *self.lock() = Some(core);
    }

    pub fn is_running(&self) -> bool {
        let mut core = self.lock();
        core.as_mut().is_some_and(|core| core.process.is_running())
    }

    pub fn take_if_running(&self) -> Option<HeldCore> {
        let mut core = self.lock().take()?;
        core.process.is_running().then_some(core)
    }

    pub fn phase(&self) -> Phase {
        let core = self.lock();
        core.as_ref().map_or(Phase::Closing, |core| core.phase)
    }

    pub fn hear(
        &self,
        reply: Reply,
    ) {
        if let Some(core) = self.lock().as_mut() {
            core.phase = core.phase.after(reply);
        }
    }

    pub fn close(&self) {
        if let Some(core) = self.lock().as_mut() {
            core.phase = Phase::Closing;
        }
    }

    pub fn kill(&self) {
        if let Some(core) = self.lock().as_mut() {
            core.phase = Phase::Closing;
            core.process.kill();
        }
    }

    fn lock(&self) -> MutexGuard<'_, Option<HeldCore>> {
        self.core.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

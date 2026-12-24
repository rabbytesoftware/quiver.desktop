use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::held_core::HeldCore;
use super::known_phase::KnownPhase;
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

    pub fn known_phase(&self) -> Option<KnownPhase> {
        self.lock().as_ref().map(|core| core.phase.clone())
    }

    pub fn phase(&self) -> Phase {
        let known = self.known_phase();
        known.map_or(Phase::Closing, |phase| phase.now())
    }

    pub fn close(&self) {
        if let Some(phase) = self.known_phase() {
            phase.close();
        }
    }

    pub fn kill(&self) {
        self.close();
        if let Some(core) = self.lock().as_mut() {
            core.process.kill();
        }
    }

    fn lock(&self) -> MutexGuard<'_, Option<HeldCore>> {
        self.core.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

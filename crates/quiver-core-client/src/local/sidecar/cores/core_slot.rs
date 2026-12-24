use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::HeldCore;
use crate::local::sidecar::hearing::{KnownCore, Phase, Starter};

#[derive(Clone, Default)]
pub(in crate::local::sidecar) struct CoreSlot {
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

    pub fn known(&self) -> Option<KnownCore> {
        self.lock().as_ref().map(|core| core.known.clone())
    }

    pub fn phase(&self) -> Phase {
        let known = self.known();
        known.map_or(Phase::Closing, |core| core.phase())
    }

    pub fn may_be_asked(
        &self,
        named: Starter,
    ) -> bool {
        let core = self.lock();
        core.as_ref().is_some_and(|core| core.may_be_asked(named))
    }

    pub fn close(&self) {
        if let Some(core) = self.known() {
            core.close();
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

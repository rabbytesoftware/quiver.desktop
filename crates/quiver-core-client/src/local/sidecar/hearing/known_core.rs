use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::hearing::Reply;
use super::phase::Phase;

#[derive(Clone, Default)]
pub(super) struct KnownPhase {
    phase: Arc<Mutex<Phase>>,
}

impl KnownPhase {
    pub fn now(&self) -> Phase {
        *self.lock()
    }

    pub fn hear(
        &self,
        reply: Reply,
    ) {
        let mut phase = self.lock();
        *phase = phase.after(reply);
    }

    pub fn close(&self) {
        *self.lock() = Phase::Closing;
    }

    fn lock(&self) -> MutexGuard<'_, Phase> {
        self.phase.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::standing::Standing;
use super::{Heard, Phase};

#[derive(Clone, Default)]
pub(in crate::local::sidecar) struct KnownCore {
    standing: Arc<Mutex<Standing>>,
}

impl KnownCore {
    pub fn phase(&self) -> Phase {
        self.lock().phase
    }

    pub fn has_lost_its_socket(&self) -> bool {
        self.lock().has_lost_its_socket
    }

    pub fn hear(
        &self,
        heard: Heard,
    ) {
        self.lock().hear(heard);
    }

    pub fn close(&self) {
        self.lock().phase = Phase::Closing;
    }

    fn lock(&self) -> MutexGuard<'_, Standing> {
        self.standing.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

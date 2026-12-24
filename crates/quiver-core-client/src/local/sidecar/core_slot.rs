use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::core_process::CoreProcess;

#[derive(Clone, Default)]
pub(super) struct CoreSlot {
    core: Arc<Mutex<Option<Box<dyn CoreProcess>>>>,
}

impl CoreSlot {
    pub fn put(
        &self,
        core: Box<dyn CoreProcess>,
    ) {
        *self.lock() = Some(core);
    }

    pub fn is_running(&self) -> bool {
        self.lock().as_mut().is_some_and(|core| core.is_running())
    }

    pub fn take_if_running(&self) -> Option<Box<dyn CoreProcess>> {
        let mut core = self.lock().take()?;
        core.is_running().then_some(core)
    }

    pub fn kill(&self) {
        if let Some(core) = self.lock().as_mut() {
            core.kill();
        }
    }

    fn lock(&self) -> MutexGuard<'_, Option<Box<dyn CoreProcess>>> {
        self.core.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

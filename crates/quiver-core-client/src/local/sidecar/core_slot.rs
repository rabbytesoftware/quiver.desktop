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
        Self::let_go_if_ended(&mut self.lock())
    }

    pub fn take(&self) -> Option<Box<dyn CoreProcess>> {
        let mut core = self.lock();
        Self::let_go_if_ended(&mut core);
        core.take()
    }

    pub fn kill(&self) {
        if let Some(core) = self.lock().as_mut() {
            core.kill();
        }
    }

    fn let_go_if_ended(slot: &mut Option<Box<dyn CoreProcess>>) -> bool {
        let is_running = slot.as_mut().is_some_and(|core| core.is_running());
        if !is_running {
            *slot = None;
        }
        is_running
    }

    fn lock(&self) -> MutexGuard<'_, Option<Box<dyn CoreProcess>>> {
        self.core.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

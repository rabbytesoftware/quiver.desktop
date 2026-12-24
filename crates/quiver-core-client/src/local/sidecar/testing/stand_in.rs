use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

use crate::local::sidecar::core_process::CoreProcess;

#[derive(Clone, Default)]
pub struct StandIn {
    has_ended: Arc<AtomicBool>,
    kills: Arc<AtomicUsize>,
}

impl StandIn {
    pub fn end(&self) {
        self.has_ended.store(true, Ordering::SeqCst);
    }

    pub fn kills(&self) -> usize {
        self.kills.load(Ordering::SeqCst)
    }
}

impl CoreProcess for StandIn {
    fn is_running(&mut self) -> bool {
        !self.has_ended.load(Ordering::SeqCst)
    }

    fn kill(&mut self) {
        self.kills.fetch_add(1, Ordering::SeqCst);
        self.end();
    }
}

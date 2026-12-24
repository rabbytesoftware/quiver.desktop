use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Clone, Default)]
pub(super) struct ConnectionMark(Arc<AtomicBool>);

impl ConnectionMark {
    pub fn is_connected(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }

    pub fn connected(&self) {
        self.0.store(true, Ordering::Release);
    }
}

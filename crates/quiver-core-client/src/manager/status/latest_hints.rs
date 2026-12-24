use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::hints::Hints;

#[derive(Default)]
pub(super) struct LatestHints(Mutex<Arc<Hints>>);

impl LatestHints {
    pub fn get(&self) -> Arc<Hints> {
        Arc::clone(&self.lock())
    }

    pub fn renew(&self) {
        *self.lock() = Arc::default();
    }

    fn lock(&self) -> MutexGuard<'_, Arc<Hints>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

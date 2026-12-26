use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, PoisonError};

use super::{Cmd, Reseeder, StreamInner};
use crate::transport::ws_manager::Subscription;

pub struct ArrowStream {
    pub(super) inner: Arc<StreamInner>,
    pub(super) subscription: Mutex<Option<Subscription>>,
}

impl ArrowStream {
    pub fn reseeder(&self) -> Reseeder {
        Reseeder(Arc::downgrade(&self.inner))
    }

    pub fn dispose(&self) {
        self.inner.disposed.store(true, Ordering::SeqCst);
        let _ = self.inner.tx.send(Cmd::Stop);
        self.subscription
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
    }
}

impl Drop for ArrowStream {
    fn drop(&mut self) {
        self.dispose();
    }
}

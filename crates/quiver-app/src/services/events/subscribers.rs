use std::sync::{Mutex, PoisonError};

use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

pub(super) struct Subscribers<T>(Mutex<Vec<UnboundedSender<T>>>);

impl<T: Clone> Subscribers<T> {
    pub(super) fn new() -> Self {
        Self(Mutex::new(Vec::new()))
    }

    pub(super) fn subscribe(&self) -> UnboundedReceiver<T> {
        let (tx, rx) = unbounded_channel();
        self.lock().push(tx);
        rx
    }

    pub(super) fn publish(
        &self,
        value: &T,
    ) {
        self.lock().retain(|tx| tx.send(value.clone()).is_ok());
    }

    pub(super) fn lock(&self) -> std::sync::MutexGuard<'_, Vec<UnboundedSender<T>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

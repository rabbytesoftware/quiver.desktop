use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::Value;
use tokio::sync::oneshot;

use super::channel::Channel;
use super::Callback;

#[derive(Clone, Default)]
pub(super) struct Channels {
    open: Arc<Mutex<HashMap<String, Channel>>>,
    listeners_so_far: Arc<AtomicU64>,
}

impl Channels {
    pub(super) fn join(
        &self,
        endpoint: &str,
        callback: Callback,
    ) -> (u64, Option<oneshot::Receiver<()>>) {
        let listener = self.listeners_so_far.fetch_add(1, Ordering::Relaxed);
        let mut open = self.lock();
        if let Some(channel) = open.get_mut(endpoint) {
            channel.listeners.push((listener, callback));
            return (listener, None);
        }
        let (channel, ended) = Channel::opened_by(listener, callback);
        open.insert(endpoint.to_owned(), channel);
        (listener, Some(ended))
    }

    pub(super) fn leave(
        &self,
        endpoint: &str,
        listener: u64,
    ) {
        drop(self.taken_out(endpoint, listener));
    }

    pub(super) fn tell(
        &self,
        endpoint: &str,
        channel: u64,
        data: &Value,
    ) {
        for callback in self.callbacks(endpoint, channel) {
            callback(data);
        }
    }

    fn taken_out(
        &self,
        endpoint: &str,
        listener: u64,
    ) -> Option<(Callback, Option<Channel>)> {
        let mut open = self.lock();
        let listeners = &mut open.get_mut(endpoint)?.listeners;
        let at = listeners.iter().position(|(id, _)| *id == listener)?;
        let (_, callback) = listeners.remove(at);
        let was_last = listeners.is_empty();
        let ended = was_last.then(|| open.remove(endpoint)).flatten();
        Some((callback, ended))
    }

    fn callbacks(
        &self,
        endpoint: &str,
        channel: u64,
    ) -> Vec<Callback> {
        let open = self.lock();
        let told = open.get(endpoint).filter(|open| open.id == channel);
        let listeners = told.into_iter().flat_map(|open| &open.listeners);
        listeners.map(|(_, callback)| callback.clone()).collect()
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, Channel>> {
        self.open.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

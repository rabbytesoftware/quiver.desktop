use std::sync::{Arc, PoisonError, RwLock};

use tokio::sync::watch;

pub struct Store<T> {
    value: Arc<RwLock<T>>,
    revision: Arc<watch::Sender<u64>>,
}

impl<T> Clone for Store<T> {
    fn clone(&self) -> Self {
        Self {
            value: Arc::clone(&self.value),
            revision: Arc::clone(&self.revision),
        }
    }
}

impl<T: Default> Default for Store<T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

impl<T> Store<T> {
    pub fn new(value: T) -> Self {
        let (tx, _rx) = watch::channel(0);
        Self {
            value: Arc::new(RwLock::new(value)),
            revision: Arc::new(tx),
        }
    }

    pub fn read<R>(
        &self,
        f: impl FnOnce(&T) -> R,
    ) -> R {
        f(&self.value.read().unwrap_or_else(PoisonError::into_inner))
    }

    pub fn update<R>(
        &self,
        f: impl FnOnce(&mut T) -> R,
    ) -> R {
        let out = self.update_quiet(f);
        self.notify();
        out
    }

    pub fn update_quiet<R>(
        &self,
        f: impl FnOnce(&mut T) -> R,
    ) -> R {
        f(&mut self.value.write().unwrap_or_else(PoisonError::into_inner))
    }

    pub fn notify(&self) {
        self.revision.send_modify(|r| *r += 1);
    }

    pub fn set(
        &self,
        value: T,
    ) {
        self.update(|v| *v = value);
    }

    #[cfg(any(test, feature = "testing"))]
    pub fn revision(&self) -> u64 {
        *self.revision.borrow()
    }

    pub fn subscribe(&self) -> watch::Receiver<u64> {
        self.revision.subscribe()
    }
}

impl<T: Clone> Store<T> {
    pub fn snapshot(&self) -> T {
        self.read(T::clone)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn update_bumps_the_revision_and_wakes_subscribers() {
        let store = Store::new(1);
        let mut rx = store.subscribe();
        store.update(|v| *v += 1);
        rx.changed().await.unwrap();
        assert_eq!(*rx.borrow(), 1);
        assert_eq!(store.snapshot(), 2);
        assert_eq!(store.revision(), 1);
    }

    #[test]
    fn clones_share_state() {
        let a = Store::new(String::from("x"));
        let b = a.clone();
        b.set("y".into());
        assert_eq!(a.read(|s| s.clone()), "y");
    }
}

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::{SecretName, Secrets};

type Event = Box<dyn FnOnce() + Send>;

#[derive(Clone, Default)]
pub struct MemorySecrets {
    values: Arc<Mutex<BTreeMap<SecretName, String>>>,
    refuses: Arc<AtomicBool>,
    damaged: Arc<Mutex<BTreeSet<SecretName>>>,
    event: Arc<Mutex<Option<Event>>>,
    reads: Arc<AtomicUsize>,
}

impl MemorySecrets {
    pub fn all(&self) -> BTreeMap<SecretName, String> {
        self.values
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn reads(&self) -> usize {
        self.reads.load(Ordering::SeqCst)
    }

    pub fn refuse(&self) {
        self.refuses.store(true, Ordering::SeqCst);
    }

    pub fn accept(&self) {
        self.refuses.store(false, Ordering::SeqCst);
        self.damaged().clear();
    }

    pub fn damage(
        &self,
        name: &SecretName,
    ) {
        self.damaged().insert(name.clone());
    }

    fn damaged(&self) -> MutexGuard<'_, BTreeSet<SecretName>> {
        self.damaged.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn check(
        &self,
        name: &SecretName,
    ) -> Result<(), String> {
        match self.damaged().contains(name) {
            true => Err("this item is damaged".into()),
            false => Ok(()),
        }
    }

    pub fn before_next_use(
        &self,
        event: impl FnOnce() + Send + 'static,
    ) {
        *self.event() = Some(Box::new(event));
    }

    fn event(&self) -> MutexGuard<'_, Option<Event>> {
        self.event.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn interrupt(&self) {
        let event = self.event().take();
        if let Some(event) = event {
            event();
        }
    }

    fn open(&self) -> Result<MutexGuard<'_, BTreeMap<SecretName, String>>, String> {
        if self.refuses.load(Ordering::SeqCst) {
            return Err("the keychain is locked".into());
        }
        Ok(self.values.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

impl Secrets for MemorySecrets {
    fn get(
        &self,
        name: &SecretName,
    ) -> Result<Option<String>, String> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        self.interrupt();
        self.check(name)?;
        Ok(self.open()?.get(name).cloned())
    }

    fn set(
        &self,
        name: &SecretName,
        value: &str,
    ) -> Result<(), String> {
        self.interrupt();
        self.open()?.insert(name.clone(), value.into());
        Ok(())
    }

    fn delete(
        &self,
        name: &SecretName,
    ) -> Result<(), String> {
        self.interrupt();
        self.check(name)?;
        self.open()?.remove(name);
        Ok(())
    }
}

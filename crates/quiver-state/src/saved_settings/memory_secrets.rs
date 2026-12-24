use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::{SecretName, Secrets};

#[derive(Clone, Default)]
pub struct MemorySecrets {
    values: Arc<Mutex<BTreeMap<SecretName, String>>>,
    refuses: Arc<AtomicBool>,
    unreadable: Arc<Mutex<BTreeSet<SecretName>>>,
}

impl MemorySecrets {
    pub fn all(&self) -> BTreeMap<SecretName, String> {
        self.values
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn refuse(&self) {
        self.refuses.store(true, Ordering::SeqCst);
    }

    pub fn accept(&self) {
        self.refuses.store(false, Ordering::SeqCst);
        self.unreadable().clear();
    }

    pub fn refuse_to_read(
        &self,
        name: &SecretName,
    ) {
        self.unreadable().insert(name.clone());
    }

    fn unreadable(&self) -> MutexGuard<'_, BTreeSet<SecretName>> {
        self.unreadable
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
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
        if self.unreadable().contains(name) {
            return Err("this secret can't be read".into());
        }
        Ok(self.open()?.get(name).cloned())
    }

    fn set(
        &self,
        name: &SecretName,
        value: &str,
    ) -> Result<(), String> {
        self.open()?.insert(name.clone(), value.into());
        Ok(())
    }

    fn delete(
        &self,
        name: &SecretName,
    ) -> Result<(), String> {
        self.open()?.remove(name);
        Ok(())
    }
}

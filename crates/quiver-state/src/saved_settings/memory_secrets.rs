use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::{SecretName, Secrets};

#[derive(Clone, Default)]
pub struct MemorySecrets {
    values: Arc<Mutex<BTreeMap<SecretName, String>>>,
    refuses: Arc<AtomicBool>,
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

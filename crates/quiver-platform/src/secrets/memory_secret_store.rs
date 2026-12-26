use std::collections::HashMap;
use std::sync::Mutex;

use super::SecretStore;
use crate::Result;

#[derive(Default)]
pub struct MemorySecretStore {
    secrets: Mutex<HashMap<String, String>>,
}

impl MemorySecretStore {
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, String>> {
        self.secrets.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl SecretStore for MemorySecretStore {
    fn set(
        &self,
        account: &str,
        secret: &str,
    ) -> Result<()> {
        self.lock().insert(account.to_owned(), secret.to_owned());
        Ok(())
    }

    fn get(
        &self,
        account: &str,
    ) -> Result<Option<String>> {
        Ok(self.lock().get(account).cloned())
    }

    fn delete(
        &self,
        account: &str,
    ) -> Result<()> {
        self.lock().remove(account);
        Ok(())
    }
}

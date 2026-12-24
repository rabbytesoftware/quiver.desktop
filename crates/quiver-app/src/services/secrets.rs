//! `quiver-core-client`'s secret store over `quiver-platform`'s (the OS keyring in the app).

use std::sync::Arc;

use quiver_core_client::stores::SecretStore;
use quiver_core_client::Error;
use quiver_platform::arrow_secret_account;
use quiver_state::saved_settings::{SecretName, Secrets};

/// Adapts any `quiver_platform::SecretStore`; `KeyringStore` in the app, `MemorySecretStore` in tests.
pub struct KeyringSecrets {
    inner: Arc<dyn quiver_platform::SecretStore>,
}

impl KeyringSecrets {
    pub fn new(inner: Arc<dyn quiver_platform::SecretStore>) -> Self {
        Self { inner }
    }

    /// The OS keyring under the service name the Tauri app used.
    pub fn keyring() -> Self {
        Self::new(Arc::new(quiver_platform::KeyringStore::new()))
    }
}

impl SecretStore for KeyringSecrets {
    fn get(
        &self,
        connection_id: &str,
    ) -> quiver_core_client::Result<String> {
        match self.inner.get(connection_id) {
            Ok(Some(token)) => Ok(token),
            Ok(None) => Err(Error::Secret(format!(
                "no saved token for connection {connection_id}"
            ))),
            Err(e) => Err(Error::Secret(e.to_string())),
        }
    }

    fn set(
        &self,
        connection_id: &str,
        token: &str,
    ) -> quiver_core_client::Result<()> {
        self.inner
            .set(connection_id, token)
            .map_err(|e| Error::Secret(e.to_string()))
    }

    fn delete(
        &self,
        connection_id: &str,
    ) -> quiver_core_client::Result<()> {
        self.inner
            .delete(connection_id)
            .map_err(|e| Error::Secret(e.to_string()))
    }
}

fn account(name: &SecretName) -> String {
    arrow_secret_account(&name.host, &name.arrow, &name.variable)
}

impl Secrets for KeyringSecrets {
    fn get(
        &self,
        name: &SecretName,
    ) -> Result<Option<String>, String> {
        self.inner
            .get(&account(name))
            .map_err(|err| err.to_string())
    }

    fn set(
        &self,
        name: &SecretName,
        value: &str,
    ) -> Result<(), String> {
        self.inner
            .set(&account(name), value)
            .map_err(|err| err.to_string())
    }

    fn delete(
        &self,
        name: &SecretName,
    ) -> Result<(), String> {
        self.inner
            .delete(&account(name))
            .map_err(|err| err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secrets() -> KeyringSecrets {
        KeyringSecrets::new(Arc::new(quiver_platform::MemorySecretStore::new()))
    }

    #[test]
    fn a_stored_token_is_returned_and_a_missing_one_is_an_error() {
        let s = secrets();
        assert!(SecretStore::get(&s, "c1").is_err());
        SecretStore::set(&s, "c1", "tok").unwrap();
        assert_eq!(SecretStore::get(&s, "c1").unwrap(), "tok");
    }

    #[test]
    fn deleting_forgets_the_token_and_deleting_nothing_is_fine() {
        let s = secrets();
        SecretStore::set(&s, "c1", "tok").unwrap();
        SecretStore::delete(&s, "c1").unwrap();
        SecretStore::delete(&s, "c1").unwrap();
        assert!(SecretStore::get(&s, "c1").is_err());
    }

    #[test]
    fn an_arrows_value_is_kept_apart_from_the_hosts_token() {
        let inner = Arc::new(quiver_platform::MemorySecretStore::new());
        let s = KeyringSecrets::new(inner.clone());
        let name = SecretName::new("c1", "game@stable", "TOKEN");
        assert_eq!(Secrets::get(&s, &name), Ok(None));
        Secrets::set(&s, &name, "hunter2").unwrap();
        assert_eq!(Secrets::get(&s, &name), Ok(Some("hunter2".into())));
        assert!(SecretStore::get(&s, "c1").is_err());
        Secrets::delete(&s, &name).unwrap();
        assert_eq!(Secrets::get(&s, &name), Ok(None));
    }
}

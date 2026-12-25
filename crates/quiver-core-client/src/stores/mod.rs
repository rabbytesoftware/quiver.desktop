mod memory;

pub use memory::{MemorySecretStore, MemorySettingsStore};

use crate::Result;

pub trait SecretStore: Send + Sync + 'static {
    fn get(
        &self,
        connection_id: &str,
    ) -> Result<String>;
    fn set(
        &self,
        connection_id: &str,
        token: &str,
    ) -> Result<()>;
    fn delete(
        &self,
        connection_id: &str,
    ) -> Result<()>;
}

pub trait SettingsStore: Send + Sync + 'static {
    fn get(
        &self,
        file: &str,
        key: &str,
    ) -> Option<serde_json::Value>;
    fn set(
        &self,
        file: &str,
        key: &str,
        value: serde_json::Value,
    ) -> Result<()>;
}

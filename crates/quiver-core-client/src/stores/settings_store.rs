use crate::Result;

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

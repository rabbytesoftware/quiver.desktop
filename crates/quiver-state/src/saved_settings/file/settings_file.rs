use serde_json::Value;

pub trait SettingsFile: Send + Sync {
    fn hosts(&self) -> Result<Vec<String>, String>;

    fn read(
        &self,
        host: &str,
    ) -> Result<Option<Value>, String>;

    fn write(
        &self,
        host: &str,
        value: Value,
    ) -> Result<(), String>;

    fn remove(
        &self,
        host: &str,
    ) -> Result<(), String>;

    fn keep_spare(
        &self,
        host: &str,
    ) -> Result<(), String>;

    fn set_aside(
        &self,
        host: &str,
    ) -> Result<String, String>;

    fn kept_copies(&self) -> Result<Vec<String>, String>;

    fn was_unreadable(&self) -> bool;
}

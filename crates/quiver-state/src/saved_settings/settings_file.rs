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
}

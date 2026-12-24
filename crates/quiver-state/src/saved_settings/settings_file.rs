use serde_json::Value;

pub trait SettingsFile: Send + Sync {
    fn read(
        &self,
        host: &str,
    ) -> Result<Option<Value>, String>;

    fn write(
        &self,
        host: &str,
        value: Value,
    ) -> Result<(), String>;
}

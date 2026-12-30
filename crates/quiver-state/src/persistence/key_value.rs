pub trait KeyValueStore: Send + Sync {
    fn get(
        &self,
        key: &str,
    ) -> Result<Option<String>, String>;
    fn set(
        &self,
        key: &str,
        value: &str,
    ) -> Result<(), String>;
}

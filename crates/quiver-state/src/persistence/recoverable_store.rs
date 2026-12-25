use super::KeyValueStore;

pub trait RecoverableStore: KeyValueStore {
    fn keys(&self) -> Result<Vec<String>, String>;

    fn keep_spare(
        &self,
        key: &str,
    ) -> Result<(), String>;

    fn set_aside(
        &self,
        key: &str,
    ) -> Result<String, String>;

    fn was_unreadable(&self) -> bool;
}

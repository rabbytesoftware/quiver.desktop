/// A tiny string store (what `localStorage` was): the app backs it with a file, tests with memory.
/// Both directions may fail (private mode, full quota, unreadable file); callers treat a failure
/// as "nothing there" / "not saved" and carry on.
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

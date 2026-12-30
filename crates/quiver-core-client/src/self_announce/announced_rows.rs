pub trait AnnouncedRows: Send + Sync {
    fn list(&self) -> Vec<String>;
    fn add(
        &self,
        identity: &str,
    );
    fn drop_identity(
        &self,
        identity: &str,
    );
}

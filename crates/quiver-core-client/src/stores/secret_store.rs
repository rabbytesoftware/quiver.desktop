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

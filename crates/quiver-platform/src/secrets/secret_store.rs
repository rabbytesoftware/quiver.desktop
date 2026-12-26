use crate::Result;

pub trait SecretStore: Send + Sync {
    fn set(
        &self,
        account: &str,
        secret: &str,
    ) -> Result<()>;
    fn get(
        &self,
        account: &str,
    ) -> Result<Option<String>>;
    fn delete(
        &self,
        account: &str,
    ) -> Result<()>;
}

use super::SecretName;

pub trait Secrets: Send + Sync {
    fn get(
        &self,
        name: &SecretName,
    ) -> Result<Option<String>, String>;

    fn set(
        &self,
        name: &SecretName,
        value: &str,
    ) -> Result<(), String>;

    fn delete(
        &self,
        name: &SecretName,
    ) -> Result<(), String>;
}

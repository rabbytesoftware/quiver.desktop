mod accounts;
#[cfg(any(test, feature = "testing"))]
mod memory_secrets;
mod renaming;
mod secret_name;
mod secrets;
mod settling;
mod writing;

#[cfg(any(test, feature = "testing"))]
pub use memory_secrets::MemorySecrets;
pub use secret_name::SecretName;
pub use secrets::Secrets;

use crate::Error;

pub(super) fn refused(
    name: &SecretName,
    message: String,
) -> Error {
    Error::Keychain {
        variable: name.variable.clone(),
        message,
    }
}

#[cfg(test)]
mod tests;

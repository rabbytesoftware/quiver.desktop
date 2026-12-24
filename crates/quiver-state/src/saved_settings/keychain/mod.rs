mod accounts;
mod cleaning_job;
mod cleaning_queue;
#[cfg(any(test, feature = "testing"))]
mod memory_secrets;
mod protecting;
mod reading;
mod secret_name;
mod secrets;
mod storing;

pub(super) use cleaning_queue::CleaningQueue;
#[cfg(any(test, feature = "testing"))]
pub use memory_secrets::MemorySecrets;
pub(super) use reading::{Reading, Readings};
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

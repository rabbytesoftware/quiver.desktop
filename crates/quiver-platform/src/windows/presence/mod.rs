mod returns;
mod windows_of_quiver;

pub use returns::Returns;

use crate::presence::{one_is_in_sight, Comeback};
use crate::{Error, Result};

#[derive(Clone, Copy, Debug, Default)]
pub struct Presence;

impl Presence {
    #[must_use]
    pub fn is_seen(&self) -> bool {
        windows_of_quiver::are_minimised()
            .ok()
            .and_then(one_is_in_sight)
            .unwrap_or(true)
    }

    pub fn watch(
        &self,
        tell: impl Fn(Comeback) + Send + Sync + 'static,
    ) -> Result<Returns> {
        Returns::told_to(tell).map_err(|error| Error::Waking(error.to_string()))
    }
}

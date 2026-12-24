mod atoms;
mod jump_clock;
mod lookout;
mod news;
mod returns;
mod screen;

pub use returns::Returns;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::presence::Comeback;
use crate::Result;

#[derive(Clone, Debug, Default)]
pub struct Presence {
    is_hidden: Arc<AtomicBool>,
}

impl Presence {
    #[must_use]
    pub fn is_seen(&self) -> bool {
        !self.is_hidden.load(Ordering::Relaxed)
    }

    pub fn watch(
        &self,
        tell: impl Fn(Comeback) + Send + Sync + 'static,
    ) -> Result<Returns> {
        Returns::told_to(Arc::clone(&self.is_hidden), tell)
    }
}

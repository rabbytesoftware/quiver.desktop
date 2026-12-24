use std::future::Future;

use tokio::sync::watch::Receiver;

use super::newest::Newest;
use crate::{Error, Result};

pub(in crate::manager) struct Wish {
    pub(super) number: u64,
    pub(super) newest: Receiver<Newest>,
}

impl Wish {
    async fn dropped(&self) -> Error {
        let mut newest = self.newest.clone();
        let is_dropped = |newest: &Newest| newest.why_dropped(self.number).is_some();
        let changed = newest.wait_for(is_dropped).await;
        let why = changed.ok().and_then(|now| now.why_dropped(self.number));
        why.unwrap_or(Error::Superseded)
    }

    pub async fn while_it_holds<T>(
        &self,
        work: impl Future<Output = T>,
    ) -> Result<T> {
        tokio::select! {
            biased;
            error = self.dropped() => Err(error),
            done = work => Ok(done),
        }
    }
}

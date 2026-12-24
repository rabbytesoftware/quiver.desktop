use super::clicks::LaterClicks;
use super::{FailedTry, Tried, Tries, TryFailure};

pub(in crate::arrow_details) struct Turn {
    pub(super) tries: Tries,
    pub(super) host: String,
    pub(super) arrow: String,
    pub(super) tried: Tried,
    pub(in crate::arrow_details) later: LaterClicks,
}

impl Turn {
    pub fn end(
        self,
        failure: Option<TryFailure>,
    ) {
        let Some(failure) = failure.filter(|_| !self.later.is_replaced()) else {
            return;
        };
        let failed = FailedTry {
            arrow: self.arrow.clone(),
            tried: self.tried.clone(),
            failure,
        };
        self.tries.keep(&self.host, failed);
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        self.tries.is_over(self);
    }
}

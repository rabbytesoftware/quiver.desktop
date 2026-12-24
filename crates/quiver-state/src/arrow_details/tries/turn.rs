use super::clicks::LaterClicks;
use super::{FailedTry, Tried, Tries, TryFailure};

pub(in crate::arrow_details) struct Turn {
    pub(super) tries: Tries,
    pub(super) host: String,
    pub(super) arrow: String,
    pub(super) shown_on: String,
    pub(super) tried: Tried,
    pub(in crate::arrow_details) later: LaterClicks,
}

impl Turn {
    pub fn shown_on(
        mut self,
        arrow: &str,
    ) -> Self {
        self.tries.close(&self.host, arrow);
        self.shown_on = arrow.into();
        self
    }

    pub fn end(
        self,
        failure: Option<TryFailure>,
    ) {
        let Some(failure) = failure.filter(|_| !self.later.is_replaced()) else {
            return;
        };
        let failed = FailedTry {
            shown_on: self.shown_on.clone(),
            acts_on: self.arrow.clone(),
            tried: self.tried.clone(),
            failure,
        };
        self.tries.keep(&self.host, failed);
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        self.tries.forget(self);
    }
}

use super::{FailedTry, Tried, Tries, TryFailure};

pub struct Turn {
    pub(super) tries: Tries,
    pub(super) host: String,
    pub(super) arrow: String,
    pub(super) tried: Tried,
}

impl Turn {
    pub fn end(
        self,
        failure: Option<TryFailure>,
    ) {
        let Some(failure) = failure else {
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

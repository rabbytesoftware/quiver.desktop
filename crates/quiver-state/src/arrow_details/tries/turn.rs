use super::clicks::LaterClicks;
use super::kept_tries::FailedTries;
use super::{FailedTry, Tried, Tries, TryEnd};

pub(in crate::arrow_details) struct Turn {
    pub(super) tries: Tries,
    pub(super) host: String,
    pub(super) arrow: String,
    pub(super) shown_on: String,
    pub(super) tried: Tried,
    pub(super) earlier: FailedTries,
    pub(in crate::arrow_details) later: LaterClicks,
}

impl Turn {
    pub fn shown_on(
        mut self,
        arrow: &str,
    ) -> Self {
        let earlier = self.tries.failed_before(&self.host, arrow);
        self.earlier.extend(earlier);
        self.shown_on = arrow.into();
        self
    }

    pub fn end(
        self,
        end: TryEnd,
    ) {
        if self.later.is_replaced() {
            return;
        }
        match end {
            TryEnd::NotTaken => {}
            TryEnd::Taken => self.tries.let_go(&self.earlier),
            TryEnd::Failed(failure) => {
                let failed = FailedTry {
                    shown_on: self.shown_on.clone(),
                    acts_on: self.arrow.clone(),
                    tried: self.tried.clone(),
                    failure,
                };
                self.tries.keep_instead(&self.host, &self.earlier, failed);
            }
        }
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        self.tries.forget(self);
    }
}

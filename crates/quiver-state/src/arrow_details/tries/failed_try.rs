use super::{Tried, TryFailure};

#[derive(Debug, Clone, PartialEq)]
pub struct FailedTry {
    pub shown_on: String,
    pub acts_on: String,
    pub tried: Tried,
    pub failure: TryFailure,
}

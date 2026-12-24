use super::{Tried, TryFailure};

#[derive(Debug, Clone, PartialEq)]
pub struct FailedTry {
    pub arrow: String,
    pub tried: Tried,
    pub failure: TryFailure,
}

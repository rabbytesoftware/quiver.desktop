use std::time::Duration;

use crate::motion::easing::{Easing, SPRING};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Pace {
    pub span: Duration,
    pub curve: Easing,
}

impl Pace {
    pub(crate) const fn spring(milliseconds: u64) -> Self {
        Self {
            span: Duration::from_millis(milliseconds),
            curve: SPRING,
        }
    }
}

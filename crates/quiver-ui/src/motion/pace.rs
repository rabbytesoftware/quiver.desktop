use std::time::Duration;

use crate::motion::cubic_bezier::CubicBezier;
use crate::motion::easing::{Easing, SPRING};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pace {
    pub(crate) span: Duration,
    pub(crate) curve: Easing,
}

impl Pace {
    pub const ROW_HOVER: Self = Self::eased(100);
    pub const CONTROL_HOVER: Self = Self::eased(120);
    pub const ROUND_HOVER: Self = Self::eased(150);
    pub(crate) const TRACK: Self = Self::eased(200);

    const fn eased(milliseconds: u64) -> Self {
        Self {
            span: Duration::from_millis(milliseconds),
            curve: Easing::Bezier(CubicBezier::EASE),
        }
    }

    pub(crate) const fn steady(span: Duration) -> Self {
        Self {
            span,
            curve: Easing::Linear,
        }
    }

    pub(crate) const fn spring(milliseconds: u64) -> Self {
        Self {
            span: Duration::from_millis(milliseconds),
            curve: SPRING,
        }
    }
}

use std::time::Duration;

use crate::motion::cubic_bezier::CubicBezier;
use crate::motion::easing::Easing;
use crate::motion::pace::Pace;

const OUTWARD: Duration = Duration::from_millis(460);
const BACK: Duration = Duration::from_millis(400);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlightWay {
    Outward,
    Back,
}

impl FlightWay {
    pub(super) fn pace(self) -> Pace {
        let span = match self {
            Self::Outward => OUTWARD,
            Self::Back => BACK,
        };
        Pace {
            span,
            curve: Easing::Bezier(CubicBezier::DEFAULT),
        }
    }
}

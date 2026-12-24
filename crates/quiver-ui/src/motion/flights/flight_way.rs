use std::time::Duration;

use crate::motion::cubic_bezier::CubicBezier;
use crate::motion::easing::Easing;
use crate::motion::pace::Pace;

const CURVE: CubicBezier = CubicBezier::new(0.2, 0.8, 0.2, 1.0);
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
            curve: Easing::Bezier(CURVE),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ways_start_fast_and_settle_slowly() {
        let curve = Easing::Bezier(CubicBezier::new(0.2, 0.8, 0.2, 1.0));
        for (way, millis) in [(FlightWay::Outward, 460), (FlightWay::Back, 400)] {
            let span = Duration::from_millis(millis);
            assert_eq!(way.pace(), Pace { span, curve }, "{way:?}");
        }
    }
}

use std::time::Duration;

use super::WheelPhase;

const SIDEWAYS_RATIO: f64 = 1.2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WheelSample {
    pub right: f64,
    pub down: f64,
    pub phase: WheelPhase,
    pub at: Duration,
}

impl WheelSample {
    pub fn is_sideways(&self) -> bool {
        self.right.abs() > self.down.abs() * SIDEWAYS_RATIO
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_movement_is_sideways_only_when_it_is_clearly_so() {
        for (right, down, expected) in [
            (10.0, 0.0, true),
            (-13.0, 10.0, true),
            (12.0, 10.0, false),
            (0.0, 10.0, false),
        ] {
            let sample = WheelSample {
                right,
                down,
                phase: WheelPhase::Moved,
                at: Duration::ZERO,
            };
            assert_eq!(sample.is_sideways(), expected, "{right}, {down}");
        }
    }
}

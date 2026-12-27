use std::ops::Range;
use std::time::Duration;

use gpui::{App, ElementId, Window};

use crate::motion::repeated::Repeated;
use crate::spinners::spinner_clock::STEP;
use crate::spinners::stepped_time::stepped_time;

const STEPS: u128 = 24;
const LENGTH: f32 = 0.2;

fn reach_after(elapsed: Duration) -> Range<f32> {
    let step = elapsed.as_nanos() / STEP.as_nanos() % STEPS;
    let end = (1.0 + LENGTH) * step as f32 / (STEPS - 1) as f32;
    (end - LENGTH).max(0.0)..end.min(1.0)
}

pub(super) fn swept(
    id: ElementId,
    window: &mut Window,
    cx: &mut App,
) -> Range<f32> {
    reach_after(stepped_time(Repeated::UnknownProgress, id, window, cx))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_enters_at_the_left_crosses_the_bar_and_begins_again() {
        let after = |steps: u32| reach_after(STEP * steps);
        assert_eq!(after(0), 0.0..0.0);
        let half = after(12);
        assert!(half.start > 0.0 && half.end < 1.0);
        assert!((half.end - half.start - LENGTH).abs() < 1e-3);
        assert_eq!(after(23), 1.0..1.0);
        assert_eq!(after(24), after(0));
    }
}

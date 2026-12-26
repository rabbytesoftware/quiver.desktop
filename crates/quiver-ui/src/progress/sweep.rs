use std::ops::Range;
use std::time::{Duration, Instant};

use gpui::{Context, ElementId, Window};

use crate::motion::repeated::Repeated;
use crate::spinners::spinner_clock::{aligned_now, wake, STEP};

const STEPS: u128 = 24;
const LENGTH: f32 = 0.2;

pub(super) struct Sweep(Instant);

impl Sweep {
    fn reach(
        &mut self,
        cx: &mut Context<Self>,
    ) -> Range<f32> {
        let now = aligned_now(cx);
        wake(Repeated::UnknownProgress, cx.entity_id(), cx);
        reach_after(now.saturating_duration_since(self.0))
    }
}

fn reach_after(elapsed: Duration) -> Range<f32> {
    let step = elapsed.as_nanos() / STEP.as_nanos() % STEPS;
    let end = (1.0 + LENGTH) * step as f32 / (STEPS - 1) as f32;
    (end - LENGTH).max(0.0)..end.min(1.0)
}

pub(super) fn swept(
    id: ElementId,
    window: &mut Window,
    cx: &mut gpui::App,
) -> Range<f32> {
    let sweep = window.use_keyed_state(id, cx, |_, cx| Sweep(aligned_now(cx)));
    sweep.update(cx, Sweep::reach)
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

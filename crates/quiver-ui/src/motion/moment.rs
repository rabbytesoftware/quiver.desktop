use std::time::{Duration, Instant};

use gpui::App;

use crate::motion::wanted_motion::WantedMotion;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moment {
    now: Instant,
    wanted: WantedMotion,
}

impl Moment {
    pub fn of(cx: &App) -> Self {
        Self::when(cx.background_executor().now(), WantedMotion::of(cx))
    }

    pub(crate) fn when(
        now: Instant,
        wanted: WantedMotion,
    ) -> Self {
        Self { now, wanted }
    }

    pub(crate) fn share_of(
        &self,
        span: Duration,
        since: &Self,
    ) -> f32 {
        let span = self.wanted.span(span);
        if span.is_zero() {
            return 1.0;
        }
        let elapsed = self.now.saturating_duration_since(since.now);
        (elapsed.as_secs_f32() / span.as_secs_f32()).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_way_is_over_at_once_when_less_motion_is_wanted() {
        const SPAN: Duration = Duration::from_millis(100);
        let start = Instant::now();
        for (wanted, after, share) in [
            (WantedMotion::Full, Duration::ZERO, 0.0),
            (WantedMotion::Full, SPAN / 2, 0.5),
            (WantedMotion::Full, 2 * SPAN, 1.0),
            (WantedMotion::Reduced, Duration::ZERO, 1.0),
        ] {
            let begun = Moment::when(start, wanted);
            let now = Moment::when(start + after, wanted);
            assert_eq!(now.share_of(SPAN, &begun), share, "{wanted:?} {after:?}");
        }
    }
}

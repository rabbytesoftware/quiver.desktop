use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use async_trait::async_trait;

use super::{TickSource, Ticks};

const NEVER_LATE_BY: Duration = Duration::from_secs(6);

struct Clock {
    allowed: Duration,
    began: Instant,
    began_at: SystemTime,
}

impl Clock {
    fn beginning(allowed: Duration) -> Self {
        Self {
            allowed,
            began: Instant::now(),
            began_at: SystemTime::now(),
        }
    }
}

pub(in crate::manager) fn of_the_clock() -> TickSource {
    Arc::new(|| Box::new(Clock::beginning(Duration::ZERO)))
}

#[async_trait]
impl Ticks for Clock {
    async fn wait(
        &mut self,
        how_long: Duration,
    ) -> Option<()> {
        self.begin(how_long);
        tokio::time::sleep(how_long).await;
        Some(())
    }

    fn begin(
        &mut self,
        allowed: Duration,
    ) {
        *self = Self::beginning(allowed);
    }

    fn has_slept(&self) -> bool {
        let passed = self.began_at.elapsed().unwrap_or_default();
        leaves_a_gap(passed, self.began.elapsed(), self.allowed)
    }
}

fn leaves_a_gap(
    passed: Duration,
    awake: Duration,
    allowed: Duration,
) -> bool {
    passed.saturating_sub(awake.min(allowed)) >= NEVER_LATE_BY
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_gap_no_computer_that_is_awake_leaves_is_sleep() {
        let secs = Duration::from_secs;
        for (passed, awake, allowed, wanted) in [
            (15, 15, 15, false),
            (20, 20, 15, false),
            (21, 21, 15, true),
            (3_600, 15, 15, true),
            (3_600, 4, 15, true),
            (9, 4, 15, false),
            (0, 15, 15, false),
        ] {
            let has_slept = leaves_a_gap(secs(passed), secs(awake), secs(allowed));
            assert_eq!(has_slept, wanted, "{passed} {awake} {allowed}");
        }
    }

    #[tokio::test]
    async fn a_wait_of_no_time_ends_and_leaves_no_gap() {
        let mut clock = of_the_clock()();
        assert_eq!(clock.wait(Duration::ZERO).await, Some(()));
        assert!(!clock.has_slept());
    }
}

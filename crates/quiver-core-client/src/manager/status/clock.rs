use std::sync::Arc;
use std::time::{Duration, SystemTime};

use async_trait::async_trait;
use tokio::time::{interval_at, Instant, Interval};

use super::{Tick, TickSource, Ticks};

const EVERY: Duration = Duration::from_secs(3);
const NEVER_AWAKE_FOR: Duration = Duration::from_secs(9);

struct Clock {
    interval: Interval,
    last: SystemTime,
}

pub(in crate::manager) fn of_the_clock() -> TickSource {
    Arc::new(|| {
        Box::new(Clock {
            interval: interval_at(Instant::now() + EVERY, EVERY),
            last: SystemTime::now(),
        })
    })
}

#[async_trait]
impl Ticks for Clock {
    async fn next(&mut self) -> Option<Tick> {
        self.interval.tick().await;
        let now = SystemTime::now();
        let tick = tick_between(self.last, now);
        self.last = now;
        Some(tick)
    }
}

fn tick_between(
    last: SystemTime,
    now: SystemTime,
) -> Tick {
    match now.duration_since(last) {
        Ok(gap) if gap >= NEVER_AWAKE_FOR => Tick::AfterSleep,
        _ => Tick::Usual,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_gap_no_computer_that_is_awake_leaves_is_sleep() {
        let last = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000);
        for (now, wanted) in [
            (last + EVERY, Tick::Usual),
            (last + NEVER_AWAKE_FOR, Tick::AfterSleep),
            (last + Duration::from_secs(3_600), Tick::AfterSleep),
            (last - Duration::from_secs(500), Tick::Usual),
        ] {
            assert_eq!(tick_between(last, now), wanted);
        }
    }
}

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

const BETWEEN_LINKS: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Default)]
pub(super) struct LinkPace(Arc<Mutex<Option<Instant>>>);

impl LinkPace {
    #[must_use]
    pub fn allows(
        &self,
        now: Instant,
    ) -> bool {
        let mut last = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let too_soon = last.is_some_and(|last| now.duration_since(last) < BETWEEN_LINKS);
        if too_soon {
            return false;
        }
        *last = Some(now);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_right_after_another_is_dropped_and_does_not_hold_up_the_next() {
        let start = Instant::now();
        let pace = LinkPace::default();
        for (after, wanted) in [(0, true), (400, false), (999, false), (1000, true)] {
            let now = start + Duration::from_millis(after);
            assert_eq!(pace.allows(now), wanted, "{after} ms");
        }
    }
}

use std::time::Duration;

use crate::types::CoreStatus;

const WHILE_READY: Duration = Duration::from_secs(15);
const WHILE_UNSEEN: Duration = Duration::from_secs(60);
const AFTER_A_MISS: Duration = Duration::from_secs(3);
const LONGEST_WHILE_LOST: Duration = Duration::from_secs(30);
const MOST_DOUBLINGS: u32 = 4;
const MISSES_TO_BE_LOST: u32 = 2;
const MISSES_PARDONED_AFTER_SLEEP: u32 = 2;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Standing {
    status: CoreStatus,
    misses: u32,
    pardoned: u32,
}

impl Standing {
    pub fn after(status: CoreStatus) -> Self {
        let misses = match status {
            CoreStatus::Ready => 0,
            CoreStatus::Starting | CoreStatus::Disconnected => 1,
        };
        Self {
            status,
            misses,
            pardoned: 0,
        }
    }

    pub fn status(&self) -> CoreStatus {
        self.status
    }

    fn is_ready(&self) -> bool {
        self.status == CoreStatus::Ready
    }

    pub fn wait(
        &self,
        is_seen: bool,
    ) -> Duration {
        if self.is_ready() && self.misses > 0 {
            return AFTER_A_MISS;
        }
        if !is_seen {
            return WHILE_UNSEEN;
        }
        if self.is_ready() {
            return WHILE_READY;
        }
        let doublings = self.misses.saturating_sub(1).min(MOST_DOUBLINGS);
        LONGEST_WHILE_LOST.min(AFTER_A_MISS * (1 << doublings))
    }

    pub fn takes_a_hint(&self) -> bool {
        !self.is_ready() || self.misses == 0
    }

    pub fn has_slept(&mut self) {
        if self.pardoned > 0 {
            return;
        }
        self.misses = 0;
        self.pardoned = MISSES_PARDONED_AFTER_SLEEP;
    }

    pub fn was_awake(&mut self) {
        if !self.is_ready() {
            self.pardoned = 0;
        }
    }

    pub fn has_seen(
        &mut self,
        is_well: bool,
    ) {
        if is_well {
            *self = Self::after(CoreStatus::Ready);
            return;
        }
        self.misses += 1;
        if self.is_ready() && self.misses >= MISSES_TO_BE_LOST + self.pardoned {
            *self = Self::after(CoreStatus::Disconnected);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn waits_of(
        standing: &mut Standing,
        misses: usize,
    ) -> Vec<u64> {
        std::iter::repeat_with(|| {
            let wait = standing.wait(true).as_secs();
            standing.has_seen(false);
            wait
        })
        .take(misses)
        .collect()
    }

    #[test]
    fn a_connection_that_is_lost_is_asked_after_3_seconds_and_then_less_often_up_to_30() {
        let mut standing = Standing::after(CoreStatus::Disconnected);
        assert_eq!(waits_of(&mut standing, 7), [3, 6, 12, 24, 30, 30, 30]);
        standing.has_seen(true);
        assert_eq!(standing, Standing::after(CoreStatus::Ready));
    }

    #[test]
    fn a_connection_that_works_is_lost_after_two_misses_in_a_row() {
        let mut standing = Standing::after(CoreStatus::Ready);
        assert_eq!(waits_of(&mut standing, 1), [15]);
        assert_eq!(standing.status(), CoreStatus::Ready);
        standing.has_seen(true);
        assert_eq!(waits_of(&mut standing, 2), [15, 3]);
        assert_eq!(standing, Standing::after(CoreStatus::Disconnected));
    }

    #[test]
    fn a_hint_is_not_taken_as_the_second_miss() {
        let mut standing = Standing::after(CoreStatus::Ready);
        assert!(standing.takes_a_hint());
        standing.has_seen(false);
        assert!(!standing.takes_a_hint());
        standing.has_seen(false);
        assert!(standing.takes_a_hint());
    }

    #[test]
    fn out_of_sight_it_asks_once_a_minute_but_a_miss_is_made_sure_of_at_once() {
        let mut standing = Standing::after(CoreStatus::Ready);
        let mut waits = Vec::new();
        for _ in 0..4 {
            waits.push(standing.wait(false).as_secs());
            standing.has_seen(false);
        }
        assert_eq!(waits, [60, 3, 60, 60]);
    }

    #[test]
    fn after_sleep_the_network_has_a_few_seconds_before_a_miss_counts() {
        let mut standing = Standing::after(CoreStatus::Ready);
        standing.has_slept();
        assert_eq!(waits_of(&mut standing, 3), [15, 3, 3]);
        assert_eq!(standing.status(), CoreStatus::Ready);
        assert_eq!(waits_of(&mut standing, 1), [3]);
        assert_eq!(standing, Standing::after(CoreStatus::Disconnected));
    }

    #[test]
    fn a_computer_that_is_late_every_time_is_pardoned_once() {
        let mut standing = Standing::after(CoreStatus::Ready);
        for _ in 0..4 {
            standing.has_slept();
            standing.has_seen(false);
        }
        assert_eq!(standing.status(), CoreStatus::Disconnected);
    }

    #[test]
    fn a_lost_connection_waits_anew_after_each_sleep_but_not_after_each_late_tick() {
        let mut standing = Standing::after(CoreStatus::Disconnected);
        waits_of(&mut standing, 5);
        standing.has_slept();
        standing.has_seen(false);
        assert_eq!(waits_of(&mut standing, 2), [3, 6]);
        standing.has_slept();
        assert_eq!(standing.wait(true).as_secs(), 12);
        standing.was_awake();
        standing.has_slept();
        standing.has_seen(false);
        assert_eq!(standing.wait(true).as_secs(), 3);
    }
}

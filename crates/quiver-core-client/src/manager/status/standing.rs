use super::Tick;
use crate::types::CoreStatus;

const TICKS_WHILE_READY: u32 = 5;
const MOST_TICKS_WHILE_LOST: u32 = 10;
const MOST_DOUBLINGS: u32 = 4;
const MISSES_TO_BE_LOST: u32 = 2;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Standing {
    status: CoreStatus,
    misses: u32,
    ticks: u32,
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
            ticks: 0,
        }
    }

    pub fn status(&self) -> CoreStatus {
        self.status
    }

    fn is_ready(&self) -> bool {
        self.status == CoreStatus::Ready
    }

    fn ticks_to_wait(&self) -> u32 {
        if self.misses == 0 {
            return TICKS_WHILE_READY;
        }
        let doublings = (self.misses - 1).min(MOST_DOUBLINGS);
        MOST_TICKS_WHILE_LOST.min(1 << doublings)
    }

    pub fn is_due(
        &mut self,
        tick: Tick,
    ) -> bool {
        self.ticks += 1;
        if tick == Tick::AfterSleep {
            self.misses = 0;
            return true;
        }
        self.ticks >= self.ticks_to_wait()
    }

    pub fn takes_a_hint(&self) -> bool {
        !self.is_ready() || self.misses == 0
    }

    pub fn has_seen(
        &mut self,
        is_well: bool,
    ) {
        self.ticks = 0;
        if is_well {
            *self = Self::after(CoreStatus::Ready);
            return;
        }
        self.misses += 1;
        if self.is_ready() && self.misses >= MISSES_TO_BE_LOST {
            *self = Self::after(CoreStatus::Disconnected);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ticks_until_due(standing: &mut Standing) -> usize {
        std::iter::repeat_with(|| standing.is_due(Tick::Usual))
            .position(|is_due| is_due)
            .unwrap()
            + 1
    }

    #[test]
    fn a_connection_that_is_lost_is_asked_after_3_seconds_and_then_less_often_up_to_30() {
        let mut standing = Standing::after(CoreStatus::Disconnected);
        let waits = [(); 7].map(|()| {
            let ticks = ticks_until_due(&mut standing);
            standing.has_seen(false);
            ticks
        });
        assert_eq!(waits, [1, 2, 4, 8, 10, 10, 10]);
        standing.has_seen(true);
        assert_eq!(standing, Standing::after(CoreStatus::Ready));
    }

    #[test]
    fn a_connection_that_works_is_lost_after_two_misses_in_a_row() {
        let mut standing = Standing::after(CoreStatus::Ready);
        assert_eq!(ticks_until_due(&mut standing), 5);
        standing.has_seen(false);
        assert_eq!(standing.status(), CoreStatus::Ready);
        assert_eq!(ticks_until_due(&mut standing), 1);
        standing.has_seen(true);
        standing.has_seen(false);
        assert_eq!(standing.status(), CoreStatus::Ready);
        standing.has_seen(false);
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
    fn a_computer_that_slept_asks_at_once_and_starts_the_waits_anew() {
        let mut ready = Standing::after(CoreStatus::Ready);
        assert!(ready.is_due(Tick::AfterSleep));
        let mut lost = Standing::after(CoreStatus::Disconnected);
        (0..5).for_each(|_| lost.has_seen(false));
        assert_eq!(ticks_until_due(&mut lost), 10);
        assert!(lost.is_due(Tick::AfterSleep));
        lost.has_seen(false);
        assert_eq!(ticks_until_due(&mut lost), 1);
    }
}

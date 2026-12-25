use std::time::Duration;

use crate::i18n::en::arrow_page::downloads;
use crate::i18n::format::{format_date_here, format_time};
use crate::i18n::{Params, Translator};

const DAY_MS: i64 = 86_400_000;

#[derive(Debug, Clone, Copy)]
pub struct Clock {
    pub now_ms: i64,
    pub has_24_hours: bool,
    pub offset_ms: fn(i64) -> i64,
}

impl Clock {
    pub fn when(
        &self,
        at_ms: i64,
        translator: &Translator,
    ) -> String {
        let local = self.local(at_ms);
        let time = Params::new().with("time", format_time(local, self.has_24_hours));
        match self.day(self.now_ms) - self.day(at_ms) {
            0 => translator.t_with(downloads::TODAY, &time),
            1 => translator.t_with(downloads::YESTERDAY, &time),
            _ => {
                let both = time.with("date", format_date_here(at_ms, self.offset_ms));
                translator.t_with(downloads::ON_DATE, &both)
            }
        }
    }

    pub fn until_tomorrow(&self) -> Duration {
        let today = self.day(self.now_ms);
        let midnight = (today + 1) * DAY_MS;
        let by_this_offset = midnight - (self.offset_ms)(self.now_ms);
        let by_its_own = midnight - (self.offset_ms)(by_this_offset);
        let starts = match self.day(by_its_own) > today {
            true => by_its_own,
            false => by_this_offset,
        };
        Duration::from_millis((starts - self.now_ms).unsigned_abs())
    }

    fn local(
        &self,
        at_ms: i64,
    ) -> i64 {
        at_ms + (self.offset_ms)(at_ms)
    }

    fn day(
        &self,
        at_ms: i64,
    ) -> i64 {
        self.local(at_ms).div_euclid(DAY_MS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR_MS: i64 = 3_600_000;
    const MIDNIGHT: i64 = 20_000 * DAY_MS;
    const CHANGE: i64 = MIDNIGHT + 5 * HOUR_MS;

    fn five_behind(_: i64) -> i64 {
        -5 * HOUR_MS
    }

    fn forward_at_midnight(at_ms: i64) -> i64 {
        match at_ms < CHANGE {
            true => -5 * HOUR_MS,
            false => -4 * HOUR_MS,
        }
    }

    fn back_at_midnight(at_ms: i64) -> i64 {
        match at_ms < CHANGE {
            true => -5 * HOUR_MS,
            false => -6 * HOUR_MS,
        }
    }

    fn at(
        now_ms: i64,
        offset_ms: fn(i64) -> i64,
    ) -> Clock {
        Clock {
            now_ms,
            has_24_hours: false,
            offset_ms,
        }
    }

    #[test]
    fn a_time_is_said_by_the_day_it_was_here() {
        let words = Translator::default();
        let one_in_the_afternoon = MIDNIGHT + 18 * HOUR_MS;
        let clock = at(one_in_the_afternoon, five_behind);
        for (hours_ago, twelve, twenty_four) in [
            (0, "Today 1:00 PM", "Today 13:00"),
            (13, "Today 12:00 AM", "Today 00:00"),
            (14, "Yesterday 11:00 PM", "Yesterday 23:00"),
            (37, "Yesterday 12:00 AM", "Yesterday 00:00"),
            (38, "Oct 2, 2024 11:00 PM", "Oct 2, 2024 23:00"),
        ] {
            let ended = one_in_the_afternoon - hours_ago * HOUR_MS;
            assert_eq!(clock.when(ended, &words), twelve);
            let clock = Clock {
                has_24_hours: true,
                ..clock
            };
            assert_eq!(clock.when(ended, &words), twenty_four);
        }
    }

    #[test]
    fn the_next_day_starts_at_the_midnight_of_this_place() {
        let an_hour_before = CHANGE - HOUR_MS;
        for (offset, hours) in [
            (five_behind as fn(i64) -> i64, 1),
            (forward_at_midnight, 1),
            (back_at_midnight, 2),
        ] {
            let wait = at(an_hour_before, offset).until_tomorrow();
            assert_eq!(wait, Duration::from_secs(hours * 3600));
        }
        let a_day_before = CHANGE - 24 * HOUR_MS;
        let wait = at(a_day_before, five_behind).until_tomorrow();
        assert_eq!(wait, Duration::from_secs(24 * 3600));
    }
}

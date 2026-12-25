use std::time::{Duration, Instant};

const MOST_IN_A_ROW: u8 = 3;
const LULL: Duration = Duration::from_secs(1);

#[derive(Debug, Default)]
pub(super) struct DialogPace {
    in_a_row: u8,
    last_answer: Option<Instant>,
}

impl DialogPace {
    #[must_use]
    pub fn allows(
        &mut self,
        now: Instant,
    ) -> bool {
        let goes_on = self
            .last_answer
            .is_some_and(|last| now.saturating_duration_since(last) < LULL);
        if !goes_on {
            self.in_a_row = 0;
        }
        if self.in_a_row == MOST_IN_A_ROW {
            self.last_answer = Some(now);
            return false;
        }
        self.in_a_row += 1;
        true
    }

    pub fn answered(
        &mut self,
        now: Instant,
    ) {
        self.last_answer = Some(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_that_asks_again_and_again_is_shown_no_more_until_it_rests() {
        let start = Instant::now();
        let mut pace = DialogPace::default();
        for (after, wanted) in [
            (0, true),
            (100, true),
            (200, true),
            (300, false),
            (1200, false),
            (2100, false),
            (3100, true),
        ] {
            let now = start + Duration::from_millis(after);
            assert_eq!(pace.allows(now), wanted, "{after} ms");
            if wanted {
                pace.answered(now);
            }
        }
    }

    #[test]
    fn a_person_who_takes_their_time_still_counts_as_in_a_row() {
        let start = Instant::now();
        let mut pace = DialogPace::default();
        let mut asked = Vec::new();
        for turn in 0..4 {
            let shown = start + Duration::from_secs(60 * turn);
            asked.push(pace.allows(shown));
            pace.answered(shown + Duration::from_secs(60));
        }
        assert_eq!(asked, [true, true, true, false]);
    }
}

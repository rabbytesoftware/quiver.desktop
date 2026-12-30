use std::collections::VecDeque;

const SPAN_MS: i64 = 3_000;
const SECOND_MS: u64 = 1_000;
const FEWEST: usize = 2;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Pace {
    seen: VecDeque<(i64, u64)>,
}

impl Pace {
    pub fn note(
        &mut self,
        now_ms: i64,
        received: u64,
    ) {
        if self.seen.back().is_some_and(|(_, last)| *last > received) {
            self.seen.clear();
        }
        self.seen.push_back((now_ms, received));
        while self.seen.len() > FEWEST && self.is_old(now_ms) {
            self.seen.pop_front();
        }
    }

    fn is_old(
        &self,
        now_ms: i64,
    ) -> bool {
        self.seen
            .front()
            .is_some_and(|(at, _)| now_ms - at > SPAN_MS)
    }

    pub fn rate(&self) -> Option<u64> {
        let (began, before) = self.seen.front()?;
        let (ended, received) = self.seen.back()?;
        let span = u64::try_from(ended - began).ok().filter(|span| *span > 0)?;
        Some((received - before) * SECOND_MS / span)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rate_is_what_came_in_the_last_seconds() {
        for (seen, expected) in [
            (vec![], None),
            (vec![(0, 100)], None),
            (vec![(0, 0), (0, 100)], None),
            (vec![(0, 0), (500, 1_000)], Some(2_000)),
            (vec![(0, 0), (1_000, 9_000), (3_000, 9_000)], Some(3_000)),
            (vec![(0, 0), (4_000, 4_000), (5_000, 6_000)], Some(2_000)),
            (vec![(0, 0), (60_000, 6_000)], Some(100)),
            (vec![(0, 5_000), (1_000, 0), (2_000, 700)], Some(700)),
        ] {
            let mut pace = Pace::default();
            for (at, received) in seen.clone() {
                pace.note(at, received);
            }
            assert_eq!(pace.rate(), expected, "{seen:?}");
        }
    }
}

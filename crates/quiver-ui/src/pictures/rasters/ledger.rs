use std::collections::HashMap;
use std::hash::Hash;
use std::time::Instant;

const ROOM: usize = 128 * 1024 * 1024;
const PLACES: usize = 1024;

#[derive(Debug)]
pub(super) struct Ledger<K> {
    pub room: usize,
    pub places: usize,
    lines: HashMap<K, (usize, Instant)>,
}

impl<K> Default for Ledger<K> {
    fn default() -> Self {
        Self {
            room: ROOM,
            places: PLACES,
            lines: HashMap::new(),
        }
    }
}

impl<K: Clone + Eq + Hash> Ledger<K> {
    pub(super) fn write(
        &mut self,
        held: K,
        weight: usize,
        used: Instant,
    ) {
        self.lines.insert(held, (weight, used));
    }

    pub(super) fn strike(
        &mut self,
        held: &K,
    ) {
        self.lines.remove(held);
    }

    pub(super) fn mark_used(
        &mut self,
        held: &K,
        now: Instant,
    ) {
        if let Some((_, used)) = self.lines.get_mut(held) {
            *used = now;
        }
    }

    pub(super) fn weight(&self) -> usize {
        self.lines.values().map(|(weight, _)| weight).sum()
    }

    pub(super) fn excess(
        &self,
        spared: &K,
    ) -> Option<K> {
        if self.weight() > self.room {
            return self.oldest(spared, |weight| weight > 0);
        }
        let weightless = self.lines.values().filter(|(weight, _)| *weight == 0);
        if weightless.count() > self.places {
            return self.oldest(spared, |weight| weight == 0);
        }
        None
    }

    fn oldest(
        &self,
        spared: &K,
        is_sought: impl Fn(usize) -> bool,
    ) -> Option<K> {
        self.lines
            .iter()
            .filter(|(held, (weight, _))| *held != spared && is_sought(*weight))
            .min_by_key(|(_, (_, used))| *used)
            .map(|(held, _)| held.clone())
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn emptied(
        room: usize,
        places: usize,
        lines: &[(&'static str, usize)],
        spared: &'static str,
    ) -> Vec<&'static str> {
        let start = Instant::now();
        let mut ledger = Ledger {
            room,
            places,
            ..Ledger::default()
        };
        for (age, (held, weight)) in (0..).zip(lines) {
            ledger.write(*held, *weight, start + Duration::from_secs(age));
        }
        let mut taken = Vec::new();
        while let Some(held) = ledger.excess(&spared) {
            ledger.strike(&held);
            taken.push(held);
        }
        taken
    }

    #[test]
    fn the_oldest_go_until_the_rest_has_room() {
        let lines = [("a", 4), ("failed", 0), ("b", 3), ("c", 3)];
        assert_eq!(emptied(10, 1, &lines, "c"), [""; 0]);
        assert_eq!(emptied(6, 1, &lines, "c"), ["a"]);
        assert_eq!(emptied(6, 1, &lines, "a"), ["b", "c"]);
        assert_eq!(emptied(2, 1, &lines, "c"), ["a", "b"]);
    }

    #[test]
    fn what_weighs_nothing_has_a_number_of_places() {
        let lines = [("a", 0), ("b", 0), ("drawn", 5), ("c", 0)];
        assert_eq!(emptied(5, 3, &lines, "drawn"), [""; 0]);
        assert_eq!(emptied(5, 1, &lines, "drawn"), ["a", "b"]);
    }

    #[test]
    fn what_was_used_again_is_no_longer_the_oldest() {
        let start = Instant::now();
        let mut ledger = Ledger {
            room: 1,
            ..Ledger::default()
        };
        ledger.write("a", 1, start);
        ledger.write("b", 1, start + Duration::from_secs(1));
        ledger.mark_used(&"a", start + Duration::from_secs(2));
        assert_eq!(ledger.excess(&"c"), Some("b"));
    }
}

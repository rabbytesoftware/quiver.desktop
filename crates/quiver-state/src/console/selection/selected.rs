use std::ops::Range;

use super::letters::letter_at;
use super::lines::line_at;
use super::words::word_at;
use super::{Step, TextPlace};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selected {
    anchor: TextPlace,
    head: TextPlace,
}

impl Selected {
    pub fn nothing_at(place: TextPlace) -> Self {
        Self {
            anchor: place,
            head: place,
        }
    }

    pub fn of(
        place: TextPlace,
        step: Step,
        text: &str,
    ) -> Self {
        let at = letter_at(text, place.at).start;
        let part = match step {
            Step::Letters => at..at,
            Step::Words => word_at(text, at),
            Step::Lines => line_at(text, at),
        };
        let ends_at = |at| TextPlace { at, ..place };
        Self {
            anchor: ends_at(part.start),
            head: ends_at(part.end),
        }
    }

    pub fn reaching(
        self,
        other: Self,
    ) -> Self {
        let (first, last) = (self.first(), self.last());
        if other.first() < first {
            return Self {
                anchor: last,
                head: other.first(),
            };
        }
        Self {
            anchor: first,
            head: other.last().max(last),
        }
    }

    pub fn first(&self) -> TextPlace {
        self.anchor.min(self.head)
    }

    pub fn last(&self) -> TextPlace {
        self.anchor.max(self.head)
    }

    pub fn within(
        &self,
        entry: u64,
        text: &str,
    ) -> Range<usize> {
        let (first, last) = (self.first(), self.last());
        if entry < first.entry || entry > last.entry {
            return 0..0;
        }
        let starts = match entry == first.entry {
            true => letter_at(text, first.at).start,
            false => 0,
        };
        let ends = match entry == last.entry {
            true => letter_at(text, last.at).start,
            false => text.len(),
        };
        starts..ends
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(
        entry: u64,
        at: usize,
    ) -> TextPlace {
        TextPlace { entry, at }
    }

    fn between(
        anchor: TextPlace,
        head: TextPlace,
    ) -> Selected {
        Selected { anchor, head }
    }

    #[test]
    fn a_selection_has_its_part_of_every_line_between_its_ends() {
        let ends = (place(2, 3), place(4, 2));
        for selected in [between(ends.0, ends.1), between(ends.1, ends.0)] {
            let parts = [1, 2, 3, 4, 5].map(|entry| selected.within(entry, "0123456"));
            assert_eq!(parts, [0..0, 3..7, 0..7, 0..2, 0..0]);
        }
    }

    #[test]
    fn a_text_that_became_shorter_or_has_wide_letters_is_never_cut_in_a_letter() {
        let selected = between(place(1, 2), place(1, 90));
        assert_eq!(selected.within(1, "aéb"), 1..4);
        assert_eq!(selected.within(1, "ae\u{301}b"), 1..5);
        assert_eq!(selected.within(1, ""), 0..0);
    }

    #[test]
    fn a_place_stands_for_a_letter_s_edge_a_word_or_a_line() {
        let text = "lookup slow\nnext";
        for (step, wanted) in [
            (Step::Letters, 8..8),
            (Step::Words, 7..11),
            (Step::Lines, 0..11),
        ] {
            let wanted = between(place(7, wanted.start), place(7, wanted.end));
            assert_eq!(Selected::of(place(7, 8), step, text), wanted, "{step:?}");
        }
    }

    #[test]
    fn a_selection_that_reaches_further_keeps_what_it_began_with() {
        let word = between(place(4, 2), place(4, 6));
        for (reached, wanted) in [
            (Selected::nothing_at(place(4, 4)), word),
            (
                between(place(5, 1), place(5, 3)),
                between(place(4, 2), place(5, 3)),
            ),
            (
                between(place(3, 1), place(3, 9)),
                between(place(4, 6), place(3, 1)),
            ),
        ] {
            assert_eq!(word.reaching(reached), wanted, "{reached:?}");
        }
    }
}

use std::ops::Range;

use super::words::word_at;
use super::TextPlace;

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

    pub fn word_at(
        place: TextPlace,
        text: &str,
    ) -> Self {
        let word = word_at(text, place.at);
        let ends_at = |at| TextPlace { at, ..place };
        Self {
            anchor: ends_at(word.start),
            head: ends_at(word.end),
        }
    }

    pub fn up_to(
        self,
        head: TextPlace,
    ) -> Self {
        Self { head, ..self }
    }

    pub fn where_it_began(self) -> Self {
        Self::nothing_at(self.anchor)
    }

    pub fn reaching(
        self,
        place: TextPlace,
    ) -> Self {
        let (first, last) = (self.first(), self.last());
        if place < first {
            return Self::nothing_at(last).up_to(place);
        }
        Self::nothing_at(first).up_to(place.max(last))
    }

    pub fn is_empty(&self) -> bool {
        self.anchor == self.head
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
            true => letter_before(text, first.at),
            false => 0,
        };
        let ends = match entry == last.entry {
            true => letter_before(text, last.at),
            false => text.len(),
        };
        starts..ends
    }
}

fn letter_before(
    text: &str,
    at: usize,
) -> usize {
    let mut places = (0..=at.min(text.len())).rev();
    places
        .find(|at| text.is_char_boundary(*at))
        .unwrap_or_default()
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

    #[test]
    fn a_selection_has_its_part_of_every_line_between_its_ends() {
        let from_below = Selected::nothing_at(place(4, 2)).up_to(place(2, 3));
        let from_above = Selected::nothing_at(place(2, 3)).up_to(place(4, 2));
        for selected in [from_below, from_above] {
            let parts = [1, 2, 3, 4, 5].map(|entry| selected.within(entry, "0123456"));
            assert_eq!(parts, [0..0, 3..7, 0..7, 0..2, 0..0]);
        }
    }

    #[test]
    fn a_text_that_became_shorter_or_has_wide_letters_is_never_cut_in_a_letter() {
        let selected = Selected::nothing_at(place(1, 2)).up_to(place(1, 90));
        assert_eq!(selected.within(1, "aéb"), 1..4);
        assert_eq!(selected.within(1, ""), 0..0);
    }

    #[test]
    fn a_selection_that_reaches_further_keeps_what_it_began_with() {
        let word = Selected::nothing_at(place(4, 2)).up_to(place(4, 6));
        for (reached, wanted) in [
            (place(4, 4), word),
            (
                place(5, 1),
                Selected::nothing_at(place(4, 2)).up_to(place(5, 1)),
            ),
            (
                place(3, 1),
                Selected::nothing_at(place(4, 6)).up_to(place(3, 1)),
            ),
        ] {
            assert_eq!(word.reaching(reached), wanted, "{reached:?}");
        }
    }

    #[test]
    fn a_word_is_selected_from_any_of_its_letters() {
        let selected = Selected::word_at(place(7, 8), "lookup slow");
        assert_eq!(
            selected,
            Selected::nothing_at(place(7, 7)).up_to(place(7, 11))
        );
        assert!(!selected.is_empty());
        assert!(Selected::nothing_at(place(7, 7)).is_empty());
    }
}

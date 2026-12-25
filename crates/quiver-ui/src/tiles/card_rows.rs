pub(super) const ROW_GAP: f32 = 22.0;

#[derive(Debug, PartialEq)]
pub(super) struct CardRows {
    columns: usize,
    heights: Vec<f32>,
    tops: Vec<f32>,
}

impl CardRows {
    pub fn of(
        count: usize,
        columns: usize,
        mut height_of: impl FnMut(usize) -> f32,
    ) -> Self {
        let cards: Vec<f32> = (0..count).map(&mut height_of).collect();
        let tallest = |row: &[f32]| row.iter().copied().fold(0.0, f32::max);
        let heights: Vec<f32> = cards.chunks(columns).map(tallest).collect();
        let tops = heights.iter().scan(0.0, |below, height| {
            let top = *below;
            *below = top + height + ROW_GAP;
            Some(top)
        });
        Self {
            columns,
            tops: tops.collect(),
            heights,
        }
    }

    pub fn bottom(&self) -> f32 {
        let last = self.tops.last().zip(self.heights.last());
        last.map_or(0.0, |(top, height)| top + height)
    }

    pub fn row_at(
        &self,
        place: f32,
    ) -> usize {
        self.tops
            .partition_point(|top| *top <= place)
            .saturating_sub(1)
    }

    pub fn top_and_height(
        &self,
        card: usize,
    ) -> (f32, f32) {
        let row = card / self.columns;
        (self.tops[row], self.heights[row])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARDS: [f32; 5] = [100.0, 120.0, 90.0, 80.0, 60.0];

    #[test]
    fn a_row_is_as_high_as_its_tallest_card() {
        let rows = CardRows::of(CARDS.len(), 2, |card| CARDS[card]);
        let places: Vec<_> = (0..CARDS.len())
            .map(|card| rows.top_and_height(card))
            .collect();
        let expected = [
            (0.0, 120.0),
            (0.0, 120.0),
            (142.0, 90.0),
            (142.0, 90.0),
            (254.0, 60.0),
        ];
        assert_eq!(places, expected);
        assert_eq!(rows.bottom(), 314.0);
        assert_eq!(CardRows::of(0, 2, |_| 1.0).bottom(), 0.0);
    }

    #[test]
    fn a_place_belongs_to_the_row_that_begins_above_it() {
        let rows = CardRows::of(CARDS.len(), 2, |card| CARDS[card]);
        for (place, row) in [
            (-10.0, 0),
            (0.0, 0),
            (141.0, 0),
            (142.0, 1),
            (253.0, 1),
            (900.0, 2),
        ] {
            assert_eq!(rows.row_at(place), row, "{place}");
        }
    }
}

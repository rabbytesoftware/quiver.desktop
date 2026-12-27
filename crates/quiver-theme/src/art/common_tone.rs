use std::collections::HashMap;

use crate::art::dominant_color::{is_noticeable, REAL_LIGHTNESS};
use crate::art::picture::{mean, Picture};
use crate::color::Color;
use crate::oklch::Oklch;

const CELL: u8 = 16;
const NEAR: u8 = 1;

type Cell = [u8; 3];

pub fn common_tone(picture: &Picture) -> Option<Color> {
    let seen = picture.all().count();
    let points: Vec<[u8; 3]> = picture
        .all()
        .filter(|point| !is_near_white(*point))
        .collect();
    if !is_noticeable(points.len(), seen) {
        return None;
    }
    let mut counts: HashMap<Cell, usize> = HashMap::new();
    for point in &points {
        *counts.entry(cell_of(*point)).or_default() += 1;
    }
    let size_around = |centre: Cell| -> usize {
        let near = counts.iter().filter(|(cell, _)| is_near(**cell, centre));
        near.map(|(_, count)| count).sum()
    };
    let (centre, _) = counts
        .iter()
        .max_by_key(|(cell, count)| (size_around(**cell), **count, **cell))?;
    mean(
        points
            .iter()
            .copied()
            .filter(|point| is_near(cell_of(*point), *centre)),
    )
}

fn is_near_white(point: [u8; 3]) -> bool {
    Oklch::of(Color::from_bytes(point)).l > *REAL_LIGHTNESS.end()
}

fn cell_of(point: [u8; 3]) -> Cell {
    point.map(|channel| channel / CELL)
}

fn is_near(
    cell: Cell,
    centre: Cell,
) -> bool {
    let steps = cell.into_iter().zip(centre);
    steps
        .into_iter()
        .all(|(one, other)| one.abs_diff(other) <= NEAR)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::dominant_color;

    const WHITE: [u8; 3] = [255, 255, 255];

    fn painted(parts: &[([u8; 3], usize)]) -> Vec<u8> {
        let each = parts
            .iter()
            .flat_map(|([r, g, b], count)| std::iter::repeat_n([*r, *g, *b, 255], *count));
        each.flatten().collect()
    }

    fn tones(parts: &[([u8; 3], usize)]) -> [Option<Color>; 2] {
        let pixels = painted(parts);
        let picture = Picture::new(pixels.len() / 4, 1, &pixels).expect("a picture");
        [dominant_color(&picture), common_tone(&picture)]
    }

    #[test]
    fn an_icon_without_a_real_colour_has_the_tone_most_of_it_has() {
        for (parts, tone) in [
            (&[([0, 0, 0], 60), (WHITE, 40)][..], [0, 0, 0]),
            (&[([0, 0, 0], 30), (WHITE, 70)], [0, 0, 0]),
            (&[([26, 26, 35], 80), (WHITE, 20)], [26, 26, 35]),
            (&[([34, 34, 37], 60), ([200, 200, 200], 40)], [34, 34, 37]),
            (&[([96, 77, 63], 70), (WHITE, 30)], [96, 77, 63]),
        ] {
            let wanted = [None, Some(Color::from_bytes(tone))];
            assert_eq!(tones(parts), wanted, "{parts:?}");
        }
    }

    #[test]
    fn points_near_each_other_count_as_one_tone() {
        let shaded = [
            ([30, 30, 30], 20),
            ([34, 34, 34], 20),
            ([200, 200, 200], 30),
            (WHITE, 30),
        ];
        assert_eq!(tones(&shaded)[1], Some(Color::from_bytes([32, 32, 32])));
    }

    #[test]
    fn an_icon_that_is_white_all_over_has_no_tone() {
        assert_eq!(tones(&[(WHITE, 100)]), [None, None]);
        assert_eq!(tones(&[(WHITE, 995), ([0, 0, 0], 5)]), [None, None]);
    }
}

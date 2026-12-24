use crate::color::Color;

pub const NEAR_BLACK: Color = Color::rgba(20.0 / 255.0, 18.0 / 255.0, 15.0 / 255.0, 1.0);

const FLARE: f32 = 0.05;

pub fn contrast(
    first: Color,
    second: Color,
) -> f32 {
    let (first, second) = (first.luminance() + FLARE, second.luminance() + FLARE);
    first.max(second) / first.min(second)
}

pub fn ink_on(grounds: &[Color]) -> Color {
    let least = |ink: Color| {
        let ratios = grounds.iter().map(|ground| contrast(ink, *ground));
        ratios.fold(f32::MAX, f32::min)
    };
    if least(NEAR_BLACK) > least(Color::WHITE) {
        return NEAR_BLACK;
    }
    Color::WHITE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contrast_runs_from_one_to_twenty_one() {
        let widest = contrast(Color::BLACK, Color::WHITE);
        assert!((widest - 21.0).abs() < 0.01, "{widest}");
        let none = contrast(NEAR_BLACK, NEAR_BLACK);
        assert!((none - 1.0).abs() < 1e-6, "{none}");
    }

    #[test]
    fn the_ink_is_the_one_the_boards_put_on_each_art() {
        const CASES: &[([u8; 3], Color)] = &[
            ([33, 3, 63], Color::WHITE),
            ([247, 244, 237], NEAR_BLACK),
            ([29, 172, 208], NEAR_BLACK),
            ([29, 100, 237], Color::WHITE),
        ];
        for &(ground, ink) in CASES {
            assert_eq!(ink_on(&[Color::from_bytes(ground)]), ink, "{ground:?}");
        }
    }

    #[test]
    fn a_gradient_takes_the_ink_that_reads_on_its_worst_part() {
        let grounds = [[230, 230, 230], [90, 90, 90]].map(Color::from_bytes);
        let ink = ink_on(&grounds);
        let least = |ink| contrast(ink, grounds[0]).min(contrast(ink, grounds[1]));
        assert!(least(ink) >= least(Color::WHITE), "{ink:?}");
        assert!(least(ink) >= least(NEAR_BLACK), "{ink:?}");
    }
}

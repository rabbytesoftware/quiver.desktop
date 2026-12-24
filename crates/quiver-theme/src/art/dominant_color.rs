use crate::art::edge_color::covering;
use crate::art::picture::{mean, Picture};
use crate::color::{Color, Oklch};

const BINS: usize = 36;
const DEGREES: f32 = 360.0;
const REAL_CHROMA: f32 = 0.06;
const REAL_LIGHTNESS: std::ops::RangeInclusive<f32> = 0.2..=0.92;
const NOTICEABLE_SHARE: f32 = 0.02;

pub(crate) fn is_real(color: Oklch) -> bool {
    color.c >= REAL_CHROMA && REAL_LIGHTNESS.contains(&color.l)
}

pub fn dominant_color(picture: &Picture) -> Option<Color> {
    let seen = picture.all().count();
    let mut bins: [Vec<[u8; 3]>; BINS] = std::array::from_fn(|_| Vec::new());
    let mut weights = [0.0_f32; BINS];
    for color in picture.all() {
        let measured = Oklch::of(Color::from_bytes(color));
        if !is_real(measured) {
            continue;
        }
        let bin = bin_of(measured.h);
        bins[bin].push(color);
        weights[bin] += measured.c;
    }
    let colored: usize = bins.iter().map(Vec::len).sum();
    if (colored as f32) < seen as f32 * NOTICEABLE_SHARE {
        return None;
    }
    let (heaviest, _) = weights
        .iter()
        .enumerate()
        .max_by(|(_, first), (_, second)| first.total_cmp(second))?;
    mean(bins[heaviest].iter().copied())
}

pub fn covering_color(picture: &Picture) -> Option<Color> {
    let colors: Vec<[u8; 3]> = picture.all().collect();
    covering(&colors).map(|found| found.color)
}

fn bin_of(hue: f32) -> usize {
    let bin = (hue / DEGREES * BINS as f32) as usize;
    bin.min(BINS - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixels(parts: &[([u8; 3], usize)]) -> Vec<u8> {
        let each = parts.iter().flat_map(|(color, count)| {
            std::iter::repeat_n([color[0], color[1], color[2], 255], *count)
        });
        each.flatten().collect()
    }

    fn dominant(parts: &[([u8; 3], usize)]) -> Option<Color> {
        let pixels = pixels(parts);
        let picture = Picture::new(pixels.len() / 4, 1, &pixels).expect("a picture");
        dominant_color(&picture)
    }

    #[test]
    fn a_small_strong_colour_wins_over_a_large_white_ground() {
        let found = dominant(&[([255, 255, 255], 80), ([220, 40, 40], 20)]);
        assert_eq!(found, Some(Color::from_bytes([220, 40, 40])));
    }

    #[test]
    fn two_colours_never_meet_in_the_middle() {
        let found = dominant(&[([220, 40, 40], 60), ([40, 60, 220], 40)]);
        assert_eq!(found, Some(Color::from_bytes([220, 40, 40])));
    }

    #[test]
    fn a_grey_icon_has_no_dominant_colour() {
        assert_eq!(dominant(&[([20, 20, 20], 50), ([200, 200, 200], 50)]), None);
        let speck = dominant(&[([20, 20, 20], 995), ([220, 40, 40], 5)]);
        assert_eq!(speck, None, "a speck is not a colour of the icon");
    }

    #[test]
    fn the_covering_colour_may_be_grey() {
        let pixels = pixels(&[([240, 240, 240], 60), ([220, 40, 40], 40)]);
        let picture = Picture::new(100, 1, &pixels).expect("a picture");
        let found = covering_color(&picture);
        assert_eq!(found, Some(Color::from_bytes([240, 240, 240])));
    }
}

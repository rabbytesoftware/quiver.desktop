use std::collections::HashMap;

use crate::art::picture::{mean, Picture};
use crate::color::Color;

const BUCKET: u8 = 16;
const NEAR: u8 = 12;
const STRIP_SHARE: usize = 100;
const BAND_SHARE: usize = 24;
const SAMPLES: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Covering {
    pub(crate) color: Color,
    pub(crate) share: f32,
}

pub(crate) fn covering(colors: &[[u8; 3]]) -> Option<Covering> {
    let mut buckets: HashMap<[u8; 3], usize> = HashMap::new();
    for color in colors {
        *buckets
            .entry(color.map(|channel| channel / BUCKET))
            .or_default() += 1;
    }
    let (fullest, _) = buckets
        .into_iter()
        .max_by_key(|(bucket, count)| (*count, *bucket))?;
    let inside = colors
        .iter()
        .copied()
        .filter(|color| color.map(|channel| channel / BUCKET) == fullest);
    let centre = mean(inside)?;
    let near = |color: &&[u8; 3]| is_near(**color, centre);
    let members = colors.iter().filter(near).count();
    Some(Covering {
        color: centre,
        share: members as f32 / colors.len() as f32,
    })
}

fn is_near(
    color: [u8; 3],
    centre: Color,
) -> bool {
    let reach = f32::from(NEAR) / f32::from(u8::MAX);
    let color = Color::from_bytes(color);
    let apart = [color.r - centre.r, color.g - centre.g, color.b - centre.b];
    apart.iter().all(|step| step.abs() <= reach)
}

pub(crate) fn left_edge(picture: &Picture) -> Vec<[u8; 3]> {
    let strip = picture.width().div_ceil(STRIP_SHARE);
    let rows = 0..picture.height();
    rows.flat_map(|y| (0..strip).filter_map(move |x| picture.seen(x, y)))
        .collect()
}

pub(crate) fn bottom_edge(picture: &Picture) -> Vec<[u8; 3]> {
    let strip = picture.height().div_ceil(STRIP_SHARE);
    let rows = picture.height() - strip..picture.height();
    rows.flat_map(|y| (0..picture.width()).filter_map(move |x| picture.seen(x, y)))
        .collect()
}

pub(crate) fn left_samples(picture: &Picture) -> Option<[Color; SAMPLES]> {
    let mut samples = [Color::BLACK; SAMPLES];
    for (step, sample) in samples.iter_mut().enumerate() {
        *sample = band(picture, step)?;
    }
    Some(samples)
}

fn band(
    picture: &Picture,
    step: usize,
) -> Option<Color> {
    let strip = picture.width().div_ceil(STRIP_SHARE);
    let centre = step * (picture.height() - 1) / (SAMPLES - 1);
    let reach = picture.height() / BAND_SHARE / 2;
    let rows = centre.saturating_sub(reach)..=(centre + reach).min(picture.height() - 1);
    mean(rows.flat_map(|y| (0..strip).filter_map(move |x| picture.seen(x, y))))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn painted(
        width: usize,
        height: usize,
        color: impl Fn(usize, usize) -> [u8; 4],
    ) -> Vec<u8> {
        (0..height)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .flat_map(|(x, y)| color(x, y))
            .collect()
    }

    #[test]
    fn the_covering_colour_is_the_most_common_one_and_not_a_mean() {
        let mut colors = vec![[200, 0, 0]; 6];
        colors.extend([[0, 0, 200]; 4]);
        let found = covering(&colors).expect("a colour");
        assert_eq!(found.color, Color::from_bytes([200, 0, 0]));
        assert!((found.share - 0.6).abs() < 1e-6, "{found:?}");
        assert_eq!(covering(&[]), None);
    }

    #[test]
    fn the_edges_are_read_from_their_own_side() {
        let pixels = painted(200, 100, |x, y| match (x, y) {
            (0..=1, _) => [10, 20, 30, 255],
            (_, 99) => [90, 80, 70, 255],
            _ => [255, 255, 255, 255],
        });
        let picture = Picture::new(200, 100, &pixels).expect("a picture");
        assert!(left_edge(&picture)
            .iter()
            .all(|color| *color == [10, 20, 30]));
        let bottom = covering(&bottom_edge(&picture)).expect("a colour");
        assert_eq!(bottom.color, Color::from_bytes([90, 80, 70]));
    }

    #[test]
    fn six_samples_run_from_the_top_to_the_bottom() {
        let pixels = painted(4, 101, |_, y| [u8::try_from(y).expect("small"), 0, 0, 255]);
        let picture = Picture::new(4, 101, &pixels).expect("a picture");
        let samples = left_samples(&picture).expect("six");
        let reds = samples.map(|sample| (sample.r * 255.0).round() as i32);
        assert_eq!(reds, [1, 20, 40, 60, 80, 99]);
    }

    #[test]
    fn a_see_through_edge_has_no_samples() {
        let pixels = vec![0; 4 * 4 * 4];
        let picture = Picture::new(4, 4, &pixels).expect("a picture");
        assert_eq!(left_samples(&picture), None);
        assert!(left_edge(&picture).is_empty());
    }
}

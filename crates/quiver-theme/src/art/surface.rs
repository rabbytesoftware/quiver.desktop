use crate::art::dominant_color::{dominant_color, is_real};
use crate::art::edge_color::{bottom_edge, covering, left_edge, left_samples};
use crate::art::picture::Picture;
use crate::color::{Color, Oklch};
use crate::contrast::{ink_on, NEAR_BLACK};
use crate::tint::Tint;

const ONE_COLOR_SHARE: f32 = 0.4;
const LIT_LUMINANCE: f32 = 0.3;
const FOOT_BAR_CHROMA: f32 = 0.15;
const FOOT_BAR_ON_LIGHT: f32 = 0.52;
const FOOT_BAR_ON_DARK: f32 = 0.84;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Side {
    Flat(Color),
    Gradient([Color; 6]),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Surface {
    side: Side,
    bottom: Color,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Foot {
    pub ink: Color,
    pub bar: Color,
}

impl Surface {
    pub fn of(banner: &Picture) -> Option<Self> {
        Some(Self {
            side: side_of(banner)?,
            bottom: covering(&bottom_edge(banner))?.color,
        })
    }

    pub fn flat(color: Color) -> Self {
        Self {
            side: Side::Flat(color),
            bottom: color,
        }
    }

    pub fn side(&self) -> Side {
        self.side
    }

    pub fn bottom(&self) -> Color {
        self.bottom
    }

    pub fn ink(&self) -> Color {
        match &self.side {
            Side::Flat(color) => ink_on(&[*color]),
            Side::Gradient(samples) => ink_on(samples),
        }
    }

    pub fn foot(
        &self,
        tint: Tint,
    ) -> Foot {
        let (ink, lightness) = foot_ink(self.bottom);
        if tint.is_grey() {
            return Foot { ink, bar: ink };
        }
        let chroma = FOOT_BAR_CHROMA * tint.strength();
        Foot {
            ink,
            bar: Oklch::new(lightness, chroma, tint.hue()).to_color(),
        }
    }
}

fn side_of(banner: &Picture) -> Option<Side> {
    let left = covering(&left_edge(banner))?;
    if left.share >= ONE_COLOR_SHARE {
        return Some(Side::Flat(left.color));
    }
    left_samples(banner).map(Side::Gradient)
}

fn foot_ink(ground: Color) -> (Color, f32) {
    if ground.luminance() > LIT_LUMINANCE {
        return (NEAR_BLACK, FOOT_BAR_ON_LIGHT);
    }
    (Color::WHITE, FOOT_BAR_ON_DARK)
}

pub fn theme_color(
    banner: Option<&Picture>,
    icon: Option<&Picture>,
) -> Option<Color> {
    let edge = banner.and_then(|banner| covering(&left_edge(banner)));
    let edge = edge.map(|found| found.color);
    edge.filter(|color| is_real(Oklch::of(*color)))
        .or_else(|| icon.and_then(dominant_color))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contrast::contrast;

    const SIDE: usize = 100;

    fn rows(color: impl Fn(usize) -> [u8; 3]) -> Vec<u8> {
        (0..SIDE)
            .flat_map(|y| std::iter::repeat_n(color(y), SIDE))
            .flat_map(|[r, g, b]| [r, g, b, 255])
            .collect()
    }

    fn picture(pixels: &[u8]) -> Picture<'_> {
        Picture::new(SIDE, SIDE, pixels).expect("a square")
    }

    fn stripes(y: usize) -> [u8; 3] {
        let step = u8::try_from(y).expect("small");
        [step * 2, 40, 200 - step]
    }

    #[test]
    fn one_colour_over_forty_percent_of_the_edge_is_the_whole_side() {
        let flat = rows(|y| if y < 45 { [33, 3, 63] } else { stripes(y) });
        let surface = Surface::of(&picture(&flat)).expect("a surface");
        assert_eq!(surface.side(), Side::Flat(Color::from_bytes([33, 3, 63])));
        assert_eq!(surface.ink(), Color::WHITE);
    }

    #[test]
    fn an_edge_of_many_colours_becomes_a_gradient() {
        let many = rows(stripes);
        let surface = Surface::of(&picture(&many)).expect("a surface");
        let Side::Gradient(samples) = surface.side() else {
            panic!("a gradient: {surface:?}");
        };
        assert_ne!(samples[0], samples[5]);
        let ink = surface.ink();
        let least = |ink| {
            samples
                .iter()
                .map(|at| contrast(ink, *at))
                .fold(21.0, f32::min)
        };
        assert!(least(ink) >= least(NEAR_BLACK).max(least(Color::WHITE)));
    }

    #[test]
    fn a_see_through_banner_has_no_surface() {
        let clear = vec![0; SIDE * SIDE * 4];
        assert_eq!(Surface::of(&picture(&clear)), None);
    }

    #[test]
    fn the_window_takes_the_edge_when_it_is_a_colour_and_the_icon_otherwise() {
        let purple = rows(|_| [33, 3, 63]);
        let paper = rows(|_| [249, 247, 245]);
        let red = rows(|_| [220, 40, 40]);
        let grey = rows(|_| [90, 90, 90]);
        let of =
            |banner: &[u8], icon: &[u8]| theme_color(Some(&picture(banner)), Some(&picture(icon)));
        assert_eq!(of(&purple, &red), Some(Color::from_bytes([33, 3, 63])));
        assert_eq!(of(&paper, &red), Some(Color::from_bytes([220, 40, 40])));
        assert_eq!(of(&paper, &grey), None);
        assert_eq!(theme_color(None, None), None);
    }

    #[test]
    fn the_foot_reads_on_the_bottom_of_the_art() {
        let orange = Surface::flat(Color::from_bytes([255, 179, 63]));
        let night = Surface::flat(Color::from_bytes([7, 7, 7]));
        let tint = Tint::of(Color::from_bytes([33, 3, 63]));
        assert_eq!(orange.foot(tint).ink, NEAR_BLACK);
        assert_eq!(night.foot(tint).ink, Color::WHITE);
        assert_eq!(night.foot(Tint::GREY).bar, Color::WHITE);
        for surface in [orange, night] {
            let ratio = contrast(surface.foot(tint).bar, surface.bottom());
            assert!(ratio >= 3.0, "{surface:?}: {ratio}");
        }
    }
}

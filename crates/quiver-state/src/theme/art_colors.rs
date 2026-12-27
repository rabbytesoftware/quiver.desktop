use quiver_theme::art::{common_tone, dominant_color, edge_color, Picture, Surface};
use quiver_theme::Color;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArtColors {
    pub surface: Option<Surface>,
    pub edge: Option<Color>,
    pub dominant: Option<Color>,
    pub tone: Option<Color>,
}

impl ArtColors {
    pub fn of(picture: &Picture) -> Self {
        let dominant = dominant_color(picture);
        Self {
            surface: Surface::of(picture),
            edge: edge_color(picture),
            dominant,
            tone: dominant.is_none().then(|| common_tone(picture)).flatten(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHITE: [u8; 4] = [255, 255, 255, 255];

    fn icon(ink: [u8; 3]) -> ArtColors {
        let [r, g, b] = ink;
        let pixels = [[r, g, b, 255], WHITE].concat();
        ArtColors::of(&Picture::new(1, 2, &pixels).expect("a picture"))
    }

    #[test]
    fn an_icon_has_its_real_colour_or_else_its_commonest_tone() {
        let of = |ink| Some(Color::from_bytes(ink));
        for (ink, dominant, tone) in [
            ([2, 55, 137], of([2, 55, 137]), None),
            ([106, 141, 205], of([106, 141, 205]), None),
            ([0, 0, 0], None, of([0, 0, 0])),
            ([255, 255, 255], None, None),
        ] {
            let colors = icon(ink);
            assert_eq!((colors.dominant, colors.tone), (dominant, tone), "{ink:?}");
        }
    }
}

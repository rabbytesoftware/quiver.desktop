use quiver_theme::art::{dominant_color, edge_color, Picture, Surface};
use quiver_theme::Color;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArtColors {
    pub surface: Option<Surface>,
    pub edge: Option<Color>,
    pub dominant: Option<Color>,
}

impl ArtColors {
    pub fn of(picture: &Picture) -> Self {
        Self {
            surface: Surface::of(picture),
            edge: edge_color(picture),
            dominant: dominant_color(picture),
        }
    }
}

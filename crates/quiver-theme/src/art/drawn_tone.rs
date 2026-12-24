use crate::color::Color;
use crate::oklch::Oklch;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawnTone {
    pub(crate) lightness: f32,
    pub(crate) chroma: f32,
}

impl DrawnTone {
    pub fn of_hue(
        self,
        hue: f32,
    ) -> Color {
        Oklch::new(self.lightness, self.chroma, hue).to_color()
    }
}

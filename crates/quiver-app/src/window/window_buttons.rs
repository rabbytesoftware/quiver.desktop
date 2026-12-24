use gpui::{point, px, Pixels, Point};

pub const MAIN_HEADER: f32 = 44.0;
pub const ARROW_HEADER: f32 = 46.0;
const LEFT: f32 = 12.0;
const BUTTON_HEIGHT: f32 = 14.0;

pub fn centred_in(header: f32) -> Point<Pixels> {
    point(px(LEFT), px((header - BUTTON_HEIGHT) / 2.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_buttons_sit_in_the_middle_of_each_header() {
        assert_eq!(centred_in(MAIN_HEADER), point(px(12.0), px(15.0)));
        assert_eq!(centred_in(ARROW_HEADER), point(px(12.0), px(16.0)));
    }
}

use gpui::{point, px, Pixels, Point, Window};
use quiver_state::shell::WindowButtons;

pub const MAIN_HEADER: f32 = 44.0;
pub const ARROW_HEADER: f32 = 46.0;
const LEFT: f32 = 12.0;
const BUTTON_HEIGHT: f32 = 14.0;

pub fn centred_in(header: f32) -> Point<Pixels> {
    point(px(LEFT), px((header - BUTTON_HEIGHT) / 2.0))
}

pub fn buttons_of(window: &Window) -> WindowButtons {
    match window.is_fullscreen() {
        true => WindowButtons::InATitleBar,
        false => WindowButtons::HERE,
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;

    #[gpui::test]
    fn a_window_that_fills_the_screen_has_no_buttons_over_the_app(cx: &mut TestAppContext) {
        cx.add_empty_window().update(|window, _| {
            assert_eq!(buttons_of(window), WindowButtons::HERE);
            window.toggle_fullscreen();
            assert_eq!(buttons_of(window), WindowButtons::InATitleBar);
        });
    }

    #[test]
    fn the_buttons_sit_in_the_middle_of_each_header() {
        assert_eq!(centred_in(MAIN_HEADER), point(px(12.0), px(15.0)));
        assert_eq!(centred_in(ARROW_HEADER), point(px(12.0), px(16.0)));
    }
}

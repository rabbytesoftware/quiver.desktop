use gpui::{point, px, App, Pixels, Point, Window};

pub const MAIN_HEADER: f32 = 44.0;
pub const ARROW_HEADER: f32 = 46.0;
const LEFT: f32 = 12.0;
const BUTTON_HEIGHT: f32 = 14.0;

pub fn centred_in(header: f32) -> Point<Pixels> {
    point(px(LEFT), px((header - BUTTON_HEIGHT) / 2.0))
}

pub fn follow_header(
    window: &mut Window,
    cx: &mut App,
    header: f32,
    shift: Point<Pixels>,
) {
    let moved = window.use_keyed_state("window-buttons", cx, |_, _| false);
    let rests = shift == Point::default();
    if rests && !*moved.read(cx) {
        return;
    }
    moved.update(cx, |moved, _| *moved = !rests);
    place(window, centred_in(header) + shift);
}

#[cfg(target_os = "macos")]
fn place(
    window: &Window,
    at: Point<Pixels>,
) {
    quiver_platform::macos::place_window_buttons(window, (at.x.into(), at.y.into()));
}

#[cfg(not(target_os = "macos"))]
fn place(
    _: &Window,
    _: Point<Pixels>,
) {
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

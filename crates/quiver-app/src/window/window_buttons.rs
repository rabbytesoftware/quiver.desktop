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
    let spot = moved.update(cx, |moved, _| next_spot(moved, header, shift));
    if let Some(spot) = spot {
        place(window, spot);
    }
}

fn next_spot(
    moved: &mut bool,
    header: f32,
    shift: Point<Pixels>,
) -> Option<Point<Pixels>> {
    let rests = shift == Point::default();
    if rests && !*moved {
        return None;
    }
    *moved = !rests;
    Some(centred_in(header) + shift)
}

#[cfg(target_os = "macos")]
fn place(
    window: &Window,
    at: Point<Pixels>,
) {
    quiver_platform::macos::place_window_buttons(window, at.x.into(), at.y.into());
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

    #[test]
    fn the_buttons_move_with_the_header_and_go_home_once() {
        let home = centred_in(MAIN_HEADER);
        let shift = point(px(-40.0), px(0.0));
        let mut moved = false;
        let mut next = |shift| next_spot(&mut moved, MAIN_HEADER, shift);
        assert_eq!(next(Point::default()), None);
        assert_eq!(next(shift), Some(home + shift));
        assert_eq!(next(shift), Some(home + shift));
        assert_eq!(next(Point::default()), Some(home));
        assert_eq!(next(Point::default()), None);
    }
}

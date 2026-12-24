use std::time::Duration;

use gpui::{App, ElementId, Window};

use crate::motion::easing::Easing;
use crate::motion::glide::glided;
use crate::motion::pace::Pace;
use crate::tiles::tile_strip::HEIGHT;

const RISE: Pace = Pace {
    span: Duration::from_millis(40),
    curve: Easing::Stops(&[
        (0.0, 0.0),
        (0.25, 0.35),
        (0.5, 0.7),
        (0.75, 0.92),
        (1.0, 1.0),
    ]),
};

const FALL: Pace = Pace {
    span: Duration::from_millis(300),
    curve: Easing::Stops(&[
        (0.0, 0.0),
        (0.083, 0.15),
        (0.167, 0.32),
        (0.25, 0.53),
        (0.317, 0.76),
        (0.367, 0.96),
        (0.433, 0.9),
        (0.5, 0.855),
        (0.583, 0.833),
        (0.683, 0.86),
        (0.783, 0.91),
        (0.883, 0.955),
        (0.96, 0.988),
        (1.0, 1.0),
    ]),
};

pub(crate) fn lifted(
    id: impl Into<ElementId>,
    is_hovered: bool,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    if is_hovered {
        return glided(id, HEIGHT, RISE, window, cx);
    }
    glided(id, 0.0, FALL, window, cx)
}

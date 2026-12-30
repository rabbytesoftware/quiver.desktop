use std::time::Duration;

use gpui::{App, ElementId, Window};

use crate::motion::cubic_bezier::CubicBezier;
use crate::motion::easing::Easing;
use crate::motion::glide::glided;
use crate::motion::pace::Pace;

const OPENING: Pace = Pace {
    span: Duration::from_millis(460),
    curve: Easing::Bezier(CubicBezier::ZEN),
};

pub fn overview_opening(
    id: impl Into<ElementId>,
    is_open: bool,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    glided(id, f32::from(u8::from(is_open)), OPENING, window, cx)
}

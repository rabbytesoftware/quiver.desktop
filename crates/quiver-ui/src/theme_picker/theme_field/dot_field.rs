use gpui::{Pixels, Point};
use quiver_theme::gradient::ColorDot;

use crate::motion::moment::Moment;
use crate::theme_picker::theme_field::dot_travel::DotTravel;
use crate::theme_picker::theme_field::field_gesture::FieldGesture;

#[derive(Debug)]
pub(crate) struct DotField {
    pub(super) gesture: FieldGesture,
    pub(super) travel: DotTravel,
    pub(super) origin: Point<Pixels>,
}

impl DotField {
    pub(crate) fn resting(dots: &[ColorDot]) -> Self {
        Self {
            gesture: FieldGesture::default(),
            travel: DotTravel::resting(dots),
            origin: Point::default(),
        }
    }

    pub(crate) fn is_held(&self) -> bool {
        matches!(self.gesture, FieldGesture::Dragging(_))
    }

    pub(crate) fn follow(
        &mut self,
        dots: &[ColorDot],
        now: Moment,
    ) {
        match self.gesture {
            FieldGesture::Dragging(_) => self.travel.pin(dots),
            FieldGesture::Idle | FieldGesture::Pressed => self.travel.follow(dots, now),
        }
    }

    pub(crate) fn is_running(
        &self,
        now: Moment,
    ) -> bool {
        self.travel.is_running(now)
    }

    pub(super) fn spot(
        &self,
        at: Point<Pixels>,
    ) -> quiver_theme::gradient::Point {
        let local = at - self.origin;
        quiver_theme::gradient::Point::new(f64::from(local.x), f64::from(local.y))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{point, px};

    use super::*;

    #[test]
    fn a_window_position_is_read_in_the_field_s_units() {
        let mut field = DotField::resting(&[]);
        field.origin = point(px(11.0), px(11.0));
        let spot = field.spot(point(px(311.0), px(182.0)));
        assert_eq!(
            spot,
            quiver_theme::gradient::Point::new(300.0, 171.0),
            "{spot:?}"
        );
    }
}

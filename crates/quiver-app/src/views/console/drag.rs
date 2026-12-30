use gpui::{px, Pixels, Point, Task};

use super::opened::Opened;
use super::pressed::Pressed;

const STARTS_AFTER: f64 = 2.0;
const STILL_THE_SAME_PLACE: f32 = 5.0;

pub(super) struct Drag {
    began: Point<Pixels>,
    has_left_its_place: bool,
    pub(super) at: Point<Pixels>,
    pub(super) pressed: Pressed,
    pub(super) is_held: bool,
    pub(super) is_a_click: bool,
    pub(super) opened: Option<Opened>,
    pub(super) scrolling: Option<Task<()>>,
}

impl Drag {
    pub(super) fn beginning(
        at: Point<Pixels>,
        pressed: Pressed,
    ) -> Self {
        Self {
            began: at,
            has_left_its_place: false,
            at,
            pressed,
            is_held: true,
            is_a_click: true,
            opened: None,
            scrolling: None,
        }
    }

    pub(super) fn selecting(
        at: Point<Pixels>,
        pressed: Pressed,
    ) -> Self {
        Self {
            is_a_click: false,
            ..Self::beginning(at, pressed)
        }
    }

    pub(super) fn move_to(
        &mut self,
        at: Point<Pixels>,
    ) {
        self.at = at;
        self.has_left_its_place |= (at - self.began).magnitude() > STARTS_AFTER;
        self.is_a_click &= !self.has_left_its_place;
    }

    pub(super) fn began_at(
        &self,
        at: Point<Pixels>,
    ) -> bool {
        let moved = at - self.began;
        moved.x.abs().max(moved.y.abs()) <= px(STILL_THE_SAME_PLACE)
    }

    pub(super) fn is_selecting(&self) -> bool {
        self.is_held && self.has_left_its_place
    }
}

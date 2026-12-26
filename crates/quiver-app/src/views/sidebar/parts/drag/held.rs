use gpui::{Pixels, Point};
use quiver_state::sidebar::Travel;

use super::Carried;
use crate::views::carried_arrow::CarriedFrom;

pub(super) struct Held {
    pub carried: Carried,
    pub at: Point<Pixels>,
    pub is_lifted: bool,
    pressed_at: Point<Pixels>,
}

impl Held {
    pub fn pressed(
        carried: Carried,
        at: Point<Pixels>,
    ) -> Self {
        Self {
            is_lifted: carried.came_from == CarriedFrom::Page,
            carried,
            at,
            pressed_at: at,
        }
    }

    pub fn move_to(
        &mut self,
        at: Point<Pixels>,
    ) {
        let way = at - self.pressed_at;
        let travel = Travel {
            right: way.x.into(),
            down: way.y.into(),
        };
        self.at = at;
        self.is_lifted |= travel.lifts();
    }
}

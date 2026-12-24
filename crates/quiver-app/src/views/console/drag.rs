use gpui::{Pixels, Point, Task};
use quiver_state::console::{Selected, TextPlace};

use super::opened::Opened;

const STARTS_AFTER: f64 = 2.0;

pub(super) struct Drag {
    began: Point<Pixels>,
    has_left_its_place: bool,
    pub(super) at: Point<Pixels>,
    pub(super) letter: TextPlace,
    pub(super) origin: Selected,
    pub(super) is_held: bool,
    pub(super) is_a_click: bool,
    pub(super) opened: Option<Opened>,
    pub(super) scrolling: Option<Task<()>>,
}

impl Drag {
    pub(super) fn beginning(
        at: Point<Pixels>,
        letter: TextPlace,
        origin: Selected,
    ) -> Self {
        Self {
            began: at,
            has_left_its_place: false,
            at,
            letter,
            origin,
            is_held: true,
            is_a_click: true,
            opened: None,
            scrolling: None,
        }
    }

    pub(super) fn selecting(
        at: Point<Pixels>,
        letter: TextPlace,
        origin: Selected,
    ) -> Self {
        Self {
            is_a_click: false,
            ..Self::beginning(at, letter, origin)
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

    pub(super) fn is_selecting(&self) -> bool {
        self.is_held && self.has_left_its_place
    }
}

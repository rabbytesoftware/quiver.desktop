use gpui::{Bounds, Pixels};

use crate::motion::flights::art_look::ArtLook;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Landing {
    pub bounds: Bounds<Pixels>,
    pub view: Bounds<Pixels>,
    pub look: ArtLook,
}

impl Landing {
    pub fn is_in_view(&self) -> bool {
        let seen = self.bounds.intersect(&self.view).size;
        seen.width > Pixels::ZERO && seen.height > Pixels::ZERO
    }

    pub fn is_wholly_in_view(&self) -> bool {
        let (card, view) = (self.bounds, self.view);
        let is_beside = view.left() <= card.left() && card.right() <= view.right();
        is_beside && view.top() <= card.top() && card.bottom() <= view.bottom()
    }
}

use gpui::{Bounds, Pixels};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct PagePieces {
    pub page: Bounds<Pixels>,
    pub beside: [Bounds<Pixels>; 2],
    pub inside: [Bounds<Pixels>; 3],
    pub corners: [Bounds<Pixels>; 4],
}

impl PagePieces {
    pub(super) fn at_the_top(&self) -> [Bounds<Pixels>; 2] {
        let [top_left, _, top_right, _] = self.corners;
        [top_left, top_right]
    }

    pub(super) fn at_the_foot(&self) -> [Bounds<Pixels>; 2] {
        let [_, bottom_left, _, bottom_right] = self.corners;
        [bottom_left, bottom_right]
    }
}

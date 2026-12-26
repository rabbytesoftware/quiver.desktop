use gpui::{Bounds, Pixels};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct PagePieces {
    pub page: Bounds<Pixels>,
    pub beside: [Bounds<Pixels>; 2],
    pub inside: [Bounds<Pixels>; 3],
    pub corners: [Bounds<Pixels>; 4],
}

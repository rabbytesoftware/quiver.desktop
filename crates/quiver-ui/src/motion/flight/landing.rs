use gpui::{Bounds, Pixels};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Landing {
    pub bounds: Bounds<Pixels>,
    pub view: Bounds<Pixels>,
}

impl Landing {
    pub fn is_in_view(&self) -> bool {
        let seen = self.bounds.intersect(&self.view).size;
        seen.width > Pixels::ZERO && seen.height > Pixels::ZERO
    }
}

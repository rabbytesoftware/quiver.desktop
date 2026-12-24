use gpui::{App, Entity, Pixels, Point, Window};

use crate::views::carried_arrow::{CarriedArrow, CarriedRow};

#[derive(Clone)]
pub(super) struct CarriedJob {
    pub(super) id: String,
    pub(super) arrow: CarriedArrow,
}

impl CarriedJob {
    pub(super) fn lift(
        &self,
        from: Point<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<CarriedRow> {
        self.arrow.lift(from, window, cx)
    }
}

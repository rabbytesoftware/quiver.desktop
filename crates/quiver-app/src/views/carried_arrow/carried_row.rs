use gpui::prelude::*;
use gpui::{Context, Pixels, Point, Window};
use quiver_ui::TreeRow;

use super::{in_hand, CarriedArrow};

const ROW: &str = "carried-arrow";

pub struct CarriedRow {
    pub(super) arrow: CarriedArrow,
    pub(super) grabbed_at: Point<Pixels>,
}

impl Render for CarriedRow {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let arrow = &self.arrow;
        let row = TreeRow::new(ROW, arrow.icon.clone(), arrow.name.clone());
        in_hand(row, self.grabbed_at)
    }
}

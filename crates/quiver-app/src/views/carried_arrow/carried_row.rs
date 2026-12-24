use gpui::prelude::*;
use gpui::{Context, Window};
use quiver_ui::{RowLook, TreeRow};

use super::CarriedArrow;

const ROW: &str = "carried-arrow";

pub struct CarriedRow(pub(super) CarriedArrow);

impl Render for CarriedRow {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        TreeRow::new(ROW, self.0.icon.clone(), self.0.name.clone()).look(RowLook::Carried)
    }
}

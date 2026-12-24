use gpui::prelude::*;
use gpui::{Context, Pixels, Point, Window};
use quiver_ui::{Icon, TreeRow};

use super::CarriedFolder;
use crate::views::carried_arrow::in_hand;

const ROW: &str = "carried-folder";

pub(in crate::views::sidebar) struct CarriedFolderRow {
    pub folder: CarriedFolder,
    pub grabbed_at: Point<Pixels>,
}

impl Render for CarriedFolderRow {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let folder = &self.folder;
        let row = TreeRow::new(ROW, Icon::new(folder.icon), folder.name.clone());
        in_hand(row, self.grabbed_at)
    }
}

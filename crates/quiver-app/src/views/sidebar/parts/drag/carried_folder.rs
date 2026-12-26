use gpui::prelude::*;
use gpui::{App, Entity, Pixels, Point, SharedString};
use quiver_ui::IconName;

use super::CarriedFolderRow;

#[derive(Clone)]
pub(in crate::views::sidebar) struct CarriedFolder {
    pub host: String,
    pub id: String,
    pub name: SharedString,
    pub icon: IconName,
}

impl CarriedFolder {
    pub fn lift(
        &self,
        grabbed_at: Point<Pixels>,
        cx: &mut App,
    ) -> Entity<CarriedFolderRow> {
        cx.new(|_| CarriedFolderRow {
            folder: self.clone(),
            grabbed_at,
        })
    }
}

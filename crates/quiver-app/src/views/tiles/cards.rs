use gpui::{Entity, IntoElement};
use quiver_state::tile::TileInput;
use quiver_ui::{CardGrid, Tile};

use super::tile;
use crate::model::AppModel;

pub struct Cards {
    pub id: &'static str,
    pub screen: &'static str,
    pub count: usize,
    pub columns: usize,
    pub has_heading: bool,
}

impl Cards {
    pub fn grid(
        self,
        app: &Entity<AppModel>,
        card: impl Fn(usize) -> TileInput + 'static,
    ) -> CardGrid {
        let (screen, has_heading, app) = (self.screen, self.has_heading, app.clone());
        let height = move |width| Tile::height(width, has_heading);
        CardGrid::new(
            self.id,
            self.count,
            self.columns,
            height,
            move |index, width, _, cx| {
                tile(screen, card(index), width, &app, cx).into_any_element()
            },
        )
    }
}

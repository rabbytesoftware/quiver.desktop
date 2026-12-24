use std::rc::Rc;

use gpui::{ElementId, Entity, IntoElement};
use quiver_state::tile::TileInput;
use quiver_ui::{CardGrid, Tile};

use super::{tile, tile_id};
use crate::model::AppModel;

pub struct Cards {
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
        let card = Rc::new(card);
        let (own, own_ids) = (card.clone(), tile_id(screen, ""));
        let grid = CardGrid::new(
            self.count,
            self.columns,
            height,
            move |index, width, _, cx| {
                tile(screen, card(index), width, &app, cx).into_any_element()
            },
        );
        grid.recognising(move |holder, index| {
            let ElementId::Name(holder) = holder else {
                return false;
            };
            let namespace = holder.strip_prefix(own_ids.as_str());
            namespace.is_some_and(|namespace| own(index).namespace == namespace)
        })
    }
}

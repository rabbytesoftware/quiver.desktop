use std::rc::Rc;

use gpui::{App, ElementId, Entity, IntoElement, Window};
use quiver_state::tile::{heading, TileInput};
use quiver_ui::{CardGrid, Tile};

use super::{as_it_stands, tile, tile_id};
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
        let card = Rc::new(card);
        let (measured, model) = (card.clone(), app.clone());
        let height = move |index, width, window: &mut Window, cx: &mut App| {
            if !has_heading {
                return Tile::height(width);
            }
            let shown = as_it_stands(measured(index), &model, cx);
            let heading = heading(&shown, &model.read(cx).translator);
            Tile::height_with(width, heading.map(Into::into), shown.description, window)
        };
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

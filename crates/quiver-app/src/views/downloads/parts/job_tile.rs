use gpui::prelude::*;
use gpui::{App, Entity, SharedString};
use quiver_state::namespace::bare_namespace;
use quiver_state::tile::{build_tile, TileInput};
use quiver_ui::{Badge, Tile};

use crate::model::AppModel;
use crate::views::tiles;

pub(super) struct JobTile {
    pub(super) job_id: String,
    pub(super) card: TileInput,
    pub(super) badge: String,
    pub(super) line: String,
    pub(super) facts: String,
}

impl JobTile {
    pub(super) fn show(
        self,
        width: f32,
        app: &Entity<AppModel>,
        cx: &App,
    ) -> Tile {
        let card = TileInput {
            host_platform: app.read(cx).services.host.platform(),
            ..self.card
        };
        let shown = build_tile(&card);
        let id = format!("downloads.tile.{}", self.job_id);
        let probe = format!("downloads.tile.{}", bare_namespace(&card.namespace));
        let (opens, page) = (app.clone(), tiles::page_of(&card));
        let named = SharedString::from(id.clone());
        let tile = Tile::new(named, card.namespace.clone(), width, tiles::art(&shown))
            .strip(tiles::strip(&id, &shown, app, cx))
            .badge(Some(Badge::new(self.badge)))
            .heading(Some(self.line.into()))
            .caption(self.facts)
            .probe(probe, card.name.clone())
            .on_click(move |_, _, cx| {
                let page = page.clone();
                opens.update(cx, |app, cx| app.navigate(page, cx));
            });
        tiles::with_menu(tile, card, app)
    }
}

use gpui::{App, Entity, SharedString};
use quiver_state::namespace::bare_namespace;
use quiver_state::tile::{build_tile, TileInput};
use quiver_ui::{Badge, Tile};

use crate::model::AppModel;
use crate::views::hosted::hosted;
use crate::views::tiles;

pub(super) struct JobTile {
    pub(super) job_id: String,
    pub(super) card: TileInput,
    pub(super) badge: Badge,
    pub(super) line: String,
    pub(super) facts: String,
    pub(super) kept_end: Option<String>,
}

impl JobTile {
    pub(super) fn id(job: &str) -> String {
        format!("downloads.tile.{job}")
    }

    pub(super) fn show(
        self,
        width: f32,
        app: &Entity<AppModel>,
        cx: &App,
    ) -> Tile {
        let card = tiles::as_it_stands(self.card, app, cx);
        let shown = build_tile(&card);
        let id = Self::id(&self.job_id);
        let probe = format!("downloads.tile.{}", bare_namespace(&card.namespace));
        let named = SharedString::from(id.clone());
        let tile = Tile::new(named, hosted(&card.namespace), width, tiles::art(&shown))
            .strip(tiles::strip(&id, &shown, app, cx))
            .badge(Some(self.badge))
            .heading(Some(self.line.into()))
            .caption(self.facts)
            .caption_keeping_end(self.kept_end)
            .probe(probe, card.name.clone());
        tiles::opening(tile, card, id, app, cx)
    }
}

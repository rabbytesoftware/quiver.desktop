use gpui::prelude::*;
use gpui::{Context, Window};
use quiver_ui::{Tile, TileArt};

pub(super) struct Narrow(pub(super) f32);

impl Render for Narrow {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let art = TileArt::new("DOOM", "id", "D", 20.0);
        Tile::new("narrow", "github.com/a-long-publisher/doom", self.0, art)
    }
}

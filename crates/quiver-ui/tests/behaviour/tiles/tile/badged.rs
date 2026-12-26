use gpui::prelude::*;
use gpui::{div, px, Context, Window};
use quiver_ui::{Badge, Tile, TileArt};

use super::WIDTH;

pub(super) struct Badged(pub(super) &'static str);

impl Render for Badged {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let art = TileArt::new("DOOM", "id", "D", 20.0);
        let badge = Badge::new(self.0);
        let tile = Tile::new("tile", "github.com/x/doom", WIDTH, art).badge(Some(badge));
        div().p(px(40.)).child(tile)
    }
}

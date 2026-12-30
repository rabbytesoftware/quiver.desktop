use std::cell::Cell;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, Context, Window};
use quiver_ui::{ArrowIcon, Tile, TileAction, TileArt, TileStrip};

use super::WIDTH;

pub(super) struct Host {
    pub(super) started: Rc<Cell<usize>>,
    pub(super) opened: Rc<Cell<usize>>,
    pub(super) label: &'static str,
}

impl Host {
    pub(super) fn new() -> Self {
        Self {
            started: Rc::default(),
            opened: Rc::default(),
            label: "Start",
        }
    }
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let (started, opened) = (self.started.clone(), self.opened.clone());
        let art = TileArt::new("DOOM", "id", "D", 20.0)
            .banner(Some("file:///nonexistent/banner.png".into()));
        let start = TileAction::new("tile-action", self.label, move |_, _, _| {
            started.set(started.get() + 1)
        });
        div().p(px(40.)).child(
            Tile::new("tile", "github.com/x/doom", WIDTH, art)
                .strip(TileStrip::new(ArrowIcon::new("D", 20.0), "1.0.0"))
                .actions([start])
                .on_click(move |_, _, _| opened.set(opened.get() + 1)),
        )
    }
}

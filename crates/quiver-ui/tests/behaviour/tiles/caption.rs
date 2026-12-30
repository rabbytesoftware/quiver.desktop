use std::time::Duration;

use gpui::prelude::*;
use gpui::{div, px, Context, Modifiers, TestAppContext, Window};
use quiver_ui::{Tile, TileArt};

use crate::open;

const WIDTH: f32 = 288.0;
const TOOLTIP_DELAY: Duration = Duration::from_millis(500);

struct Captioned(&'static str);

impl Render for Captioned {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let art = TileArt::new("DOOM", "id", "D", 20.0);
        let tile = Tile::new("tile", "github.com/x/doom", WIDTH, art)
            .caption(self.0)
            .caption_whole_in_a_tooltip(true);
        div().p(px(40.)).child(tile)
    }
}

#[gpui::test]
fn a_caption_that_is_cut_stays_in_its_two_lines_and_is_whole_in_a_tooltip(cx: &mut TestAppContext) {
    const SHORT: &str = "A step failed";
    const LONG: &str = "The checksum of the server does not match the one in the manifest, \
        so nothing was unpacked and the version before it is still the one you have";
    const ONE_LONG_WORD: &str = "https://github.com/a/repository/releases/download/nightly/\
        a-very-long-file-name-with-its-platform-and-its-architecture-linux-amd64.tar.gz.sha256";
    const TWO_LINES: f32 = 32.4;
    for (caption, has_tooltip) in [(SHORT, false), (LONG, true), (ONE_LONG_WORD, true)] {
        let (_, cx) = open(cx, |_, _| Captioned(caption));
        let text = cx.debug_bounds("tile-caption").expect("the caption");
        assert!(text.size.width <= px(WIDTH), "{caption}");
        assert!(text.size.height <= px(TWO_LINES + 0.1), "{caption}");
        cx.simulate_mouse_move(text.center(), None, Modifiers::none());
        cx.executor().advance_clock(TOOLTIP_DELAY);
        cx.run_until_parked();
        let is_told = cx.debug_bounds("tooltip").is_some();
        assert_eq!(is_told, has_tooltip, "{caption}");
    }
}

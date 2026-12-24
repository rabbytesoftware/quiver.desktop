use gpui::prelude::*;
use gpui::{div, px, relative, white, App, Div, Hsla, Window};
use quiver_theme::{Mode, Oklch};

use crate::pictures::photo::Photo;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::palette::hsla;
use crate::tiles::art_text;
use crate::tiles::tile_art::TileArt;

const GHOST_TEXT: f32 = 320.0;
const GHOST_TRACKING: f32 = -0.06;
const GHOST_OPACITY: f32 = 0.1;
const GHOST_RIGHT: f32 = 20.0;
const GHOST_BOTTOM: f32 = -60.0;
const MARK: f32 = 132.0;
const MARK_TEXT: f32 = 76.0;
const MARK_TRACKING: f32 = -0.04;
const MARK_OPACITY: f32 = 0.95;
const MIDDLE: f32 = 0.5;

#[derive(IntoElement)]
pub(crate) struct LargeArt(pub TileArt);

impl LargeArt {
    fn mark(&self) -> Div {
        let ink = hsla(Oklch::new(0.45, 0.17, self.0.hue).to_color());
        let letter = art_text::letter(self.0.letter.clone(), MARK_TEXT, MARK_TRACKING, ink);
        let drawn = div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(white().opacity(MARK_OPACITY))
            .child(letter);
        let icon = self.0.icon.clone();
        let square = div()
            .absolute()
            .left(relative(MIDDLE))
            .top(relative(MIDDLE))
            .ml(px(-MARK / 2.0))
            .mt(px(-MARK / 2.0))
            .size(px(MARK));
        match icon {
            Some(url) => square.child(Photo::new(url).stand_in(drawn)),
            None => square.child(drawn),
        }
    }

    fn drawn(
        &self,
        mode: Mode,
    ) -> Div {
        let ink = white().opacity(GHOST_OPACITY);
        let ghost = art_text::letter(self.0.letter.clone(), GHOST_TEXT, GHOST_TRACKING, ink);
        filling()
            .debug_selector(|| "large-art-drawn".into())
            .bg(background(mode, self.0.hue))
            .child(
                div()
                    .absolute()
                    .right(px(GHOST_RIGHT))
                    .bottom(px(GHOST_BOTTOM))
                    .child(ghost),
            )
            .child(self.mark())
    }
}

impl RenderOnce for LargeArt {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let drawn = self.drawn(cx.quiver().mode);
        let Some(url) = self.0.banner.clone() else {
            return drawn;
        };
        filling().child(Photo::new(url).stand_in(drawn))
    }
}

fn background(
    mode: Mode,
    hue: f32,
) -> Hsla {
    let (lightness, chroma) = match mode {
        Mode::Light => (0.44, 0.14),
        Mode::Dark => (0.32, 0.1),
    };
    hsla(Oklch::new(lightness, chroma, hue).to_color())
}

fn filling() -> Div {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .overflow_hidden()
}

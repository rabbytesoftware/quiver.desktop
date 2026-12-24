use gpui::prelude::*;
use gpui::{div, px, relative, white, App, Corners, Div, Pixels, Size, Window};
use quiver_theme::DrawnTone;

use crate::pictures::photo::Photo;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::palette::hsla;
use crate::tiles::art_text;
use crate::tiles::flying::drawn_look::DrawnLook;
use crate::tiles::flying::drawn_mark::DrawnMark;
use crate::tiles::tile_art::{TileArt, GHOST_OPACITY, GHOST_TRACKING};

const GHOST_TEXT: f32 = 320.0;
const GHOST_RIGHT: f32 = 20.0;
const GHOST_BOTTOM: f32 = -60.0;
const MARK: f32 = 132.0;
const MARK_TEXT: f32 = 76.0;
const MARK_TRACKING: f32 = -0.04;
const MARK_OPACITY: f32 = 0.95;
const MIDDLE: f32 = 0.5;

pub(crate) fn look(
    art: &TileArt,
    tone: DrawnTone,
    size: Size<Pixels>,
) -> DrawnLook {
    let beside = |side: Pixels| (f32::from(side) - MARK) * MIDDLE;
    DrawnLook {
        ground: hsla(tone.of_hue(art.hue)).into(),
        dots: 0.0,
        ghost_text: GHOST_TEXT,
        ghost_right: GHOST_RIGHT,
        ghost_bottom: GHOST_BOTTOM,
        mark: DrawnMark {
            left: beside(size.width),
            top: beside(size.height),
            side: MARK,
            radius: 0.0,
            text: MARK_TEXT,
            tracking: MARK_TRACKING,
            opacity: MARK_OPACITY,
        },
    }
}

#[derive(IntoElement)]
pub(crate) struct LargeArt {
    pub art: TileArt,
    pub corners: Corners<Pixels>,
}

impl LargeArt {
    fn mark(&self) -> Div {
        let ink = self.art.letter_ink();
        let letter = art_text::letter(self.art.letter.clone(), MARK_TEXT, MARK_TRACKING, ink);
        let drawn = div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(white().opacity(MARK_OPACITY))
            .child(letter);
        let icon = self.art.icon.clone();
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
        tone: DrawnTone,
    ) -> Div {
        let ink = white().opacity(GHOST_OPACITY);
        let ghost = art_text::letter(self.art.letter.clone(), GHOST_TEXT, GHOST_TRACKING, ink);
        filling()
            .debug_selector(|| "large-art-drawn".into())
            .rounded_tl(self.corners.top_left)
            .rounded_tr(self.corners.top_right)
            .rounded_br(self.corners.bottom_right)
            .rounded_bl(self.corners.bottom_left)
            .bg(hsla(tone.of_hue(self.art.hue)))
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
        let drawn = self.drawn(cx.quiver().drawn);
        let Some(url) = self.art.banner.clone() else {
            return drawn;
        };
        filling().child(Photo::new(url).corners(self.corners).stand_in(drawn))
    }
}

fn filling() -> Div {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .overflow_hidden()
}

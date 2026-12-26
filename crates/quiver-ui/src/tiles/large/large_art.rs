use gpui::prelude::*;
use gpui::{div, px, relative, white, App, Corners, Div, Hsla, Pixels, Size, Window};
use quiver_theme::DrawnTone;

use crate::pictures::photo::Photo;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::palette::hsla;
use crate::tiles::art::art_text;
use crate::tiles::art::drawn_look::DrawnLook;
use crate::tiles::art::drawn_mark::DrawnMark;
use crate::tiles::art::filling::filling;
use crate::tiles::tile_art::{TileArt, GHOST_OPACITY, GHOST_TRACKING};

const GHOST_TEXT: f32 = 320.0;
const GHOST_RIGHT: f32 = 20.0;
const GHOST_BOTTOM: f32 = -60.0;
const MARK: DrawnMark = DrawnMark {
    left: 0.0,
    top: 0.0,
    side: 132.0,
    radius: 0.0,
    text: 76.0,
    tracking: -0.04,
    opacity: 0.95,
};
const MIDDLE: f32 = 0.5;

pub(super) fn own_color(
    art: &TileArt,
    tone: DrawnTone,
) -> Hsla {
    hsla(tone.of_hue(art.hue))
}

pub(crate) fn look(
    art: &TileArt,
    tone: DrawnTone,
    size: Size<Pixels>,
) -> DrawnLook {
    let beside = |side: Pixels| (f32::from(side) - MARK.side) * MIDDLE;
    DrawnLook {
        ground: own_color(art, tone).into(),
        dots: 0.0,
        ghost_text: GHOST_TEXT,
        ghost_right: GHOST_RIGHT,
        ghost_bottom: GHOST_BOTTOM,
        mark: DrawnMark {
            left: beside(size.width),
            top: beside(size.height),
            ..MARK
        },
    }
}

#[derive(IntoElement)]
pub(crate) struct LargeArt {
    pub art: TileArt,
    pub corners: Corners<Pixels>,
}

impl LargeArt {
    fn drawn(
        &self,
        tone: DrawnTone,
    ) -> Div {
        let ink = white().opacity(GHOST_OPACITY);
        let ghost = art_text::letter(self.art.letter.clone(), GHOST_TEXT, GHOST_TRACKING, ink);
        let icon = self.art.icon.clone().map(Photo::new);
        let mark = MARK.square(&self.art, icon);
        let half = px(-MARK.side * MIDDLE);
        filling()
            .debug_selector(|| "large-art-drawn".into())
            .rounded_tl(self.corners.top_left)
            .rounded_tr(self.corners.top_right)
            .rounded_br(self.corners.bottom_right)
            .rounded_bl(self.corners.bottom_left)
            .bg(own_color(&self.art, tone))
            .child(
                div()
                    .absolute()
                    .right(px(GHOST_RIGHT))
                    .bottom(px(GHOST_BOTTOM))
                    .child(ghost),
            )
            .child(
                mark.left(relative(MIDDLE))
                    .top(relative(MIDDLE))
                    .ml(half)
                    .mt(half),
            )
    }
}

impl RenderOnce for LargeArt {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let drawn = self.drawn(cx.quiver().drawn);
        let Some(banner) = self.art.banner_photo() else {
            return drawn;
        };
        filling().child(banner.corners(self.corners).stand_in(drawn))
    }
}
